use std::collections::HashMap;
use crate::ast::{Type, PrimitiveType, BinaryOp, UnaryOp, AssignOp, Pattern, LiteralPattern};
use crate::hir::{
    HirProgram, HirItem, HirStmt, HirExpr, HirMatchArm, HirStructField, HirEnumVariant, HirFunction, HirParam
};
use crate::resolver::{Resolver, SymbolKind};
use crate::token::Span;
use crate::error::{Diagnostic, ErrorCode};

pub struct TypeChecker {
    filename: String,
    source: String,
    resolver: Resolver,
    current_actor: Option<String>,
    current_return_type: Option<Type>,
    has_return_statement: bool,
}

impl TypeChecker {
    pub fn new(filename: String, source: String) -> Self {
        let resolver = Resolver::new(filename.clone(), source.clone());
        Self {
            filename,
            source,
            resolver,
            current_actor: None,
            current_return_type: None,
            has_return_statement: false,
        }
    }

    pub fn check(&mut self, prog: &mut HirProgram) -> Result<(), Diagnostic> {
        // 1. Collect all global declarations first (allows forward references)
        self.resolver.collect_globals(prog)?;

        // 2. Typecheck each item
        for item in &mut prog.items {
            self.check_item(item)?;
        }
        Ok(())
    }

    fn check_item(&mut self, item: &mut HirItem) -> Result<(), Diagnostic> {
        match item {
            HirItem::Fn(func) => {
                self.check_function(func)?;
            }
            HirItem::Actor { name, fields, methods, .. } => {
                self.current_actor = Some(name.clone());
                // Actors have self context.
                self.resolver.enter_scope();
                
                // Declare fields inside actor self scope
                for f in fields {
                    self.resolver.declare_local(
                        f.name.clone(),
                        SymbolKind::Variable { is_mut: f.is_mut, ty: f.ty.clone() },
                        f.span,
                    )?;
                }

                // Check actor methods
                for m in methods {
                    self.check_function(m)?;
                }

                self.resolver.exit_scope();
                self.current_actor = None;
            }
            HirItem::Struct { .. } => {}
            HirItem::Enum { .. } => {}
            HirItem::Import(_, _, _) => {}
        }
        Ok(())
    }

    fn check_function(&mut self, func: &mut HirFunction) -> Result<(), Diagnostic> {
        let old_return_type = self.current_return_type.clone();
        let old_has_return = self.has_return_statement;

        self.current_return_type = Some(func.return_type.clone());
        self.has_return_statement = false;

        self.resolver.enter_scope();

        // Declare parameters in the function scope
        for p in &func.params {
            let mut param_type = p.ty.clone();
            if p.name == "self" {
                if let Some(_) = &self.current_actor {
                    param_type = Type::Custom("Self".to_string(), p.span);
                }
            }
            self.resolver.declare_local(
                p.name.clone(),
                SymbolKind::Variable { is_mut: p.is_mut || p.is_inout, ty: param_type },
                p.span,
            )?;
        }

        // Typecheck body
        let body_type = self.check_expr(&mut func.body)?;

        // Verify return type matches body type (if there were no explicit return statements)
        if !self.has_return_statement && !self.types_are_compatible(&func.return_type, &body_type) {
            self.current_return_type = old_return_type;
            self.has_return_statement = old_has_return;
            return Err(Diagnostic::new(
                ErrorCode::E0101,
                "Type Mismatch in function return value",
                &self.filename,
                format!(
                    "Function `{}` is declared to return `{}`, but its body evaluated to `{}`.",
                    func.name,
                    self.type_to_string(&func.return_type),
                    self.type_to_string(&body_type)
                ),
                "Change the function return type signature, or yield a matching value from the body.",
            ).with_label(func.body.span(), "evaluated type here", true));
        }

        self.resolver.exit_scope();

        self.current_return_type = old_return_type;
        self.has_return_statement = old_has_return;
        Ok(())
    }

    fn check_stmt(&mut self, stmt: &mut HirStmt) -> Result<(), Diagnostic> {
        match stmt {
            HirStmt::Let { name, is_mut, ty, init, span } => {
                if let Some(init_expr) = init {
                    let init_type = self.check_expr(init_expr)?;
                    
                    // If type is None (placeholder), infer it from the init expression
                    if let Type::None(_) = ty {
                        *ty = init_type.clone();
                    }

                    if !self.types_are_compatible(ty, &init_type) {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Type Mismatch in variable assignment",
                            &self.filename,
                            format!(
                                "Variable `{}` has annotated type `{}`, but was initialized with type `{}`.",
                                name,
                                self.type_to_string(ty),
                                self.type_to_string(&init_type)
                            ),
                            "Match the declaration type annotation with the initialization value.",
                        ).with_label(init_expr.span(), "evaluated type here", true));
                    }
                } else {
                    // Let statement without initializer requires explicit type
                    if let Type::None(_) = ty {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Type annotation required",
                            &self.filename,
                            format!("Variable `{}` is declared without an initializer, so its type cannot be inferred.", name),
                            "Provide an explicit type annotation, e.g. let count: int",
                        ).with_label(*span, "missing type here", true));
                    }
                }

                // Register variable in local scope
                self.resolver.declare_local(
                    name.clone(),
                    SymbolKind::Variable { is_mut: *is_mut, ty: ty.clone() },
                    *span,
                )?;
            }
            HirStmt::Assign { lhs, op, rhs, span } => {
                let lhs_type = self.check_expr(lhs)?;
                let rhs_type = self.check_expr(rhs)?;

                // 1. Verify lhs is mutable
                self.check_mutability_path(lhs)?;

                // 2. Verify types match
                let is_unresolved = matches!(lhs_type, Type::None(_)) || matches!(rhs_type, Type::None(_));
                if !is_unresolved && !self.types_are_compatible(&lhs_type, &rhs_type) {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Type Mismatch in assignment",
                        &self.filename,
                        format!(
                            "Cannot assign value of type `{}` to destination of type `{}`.",
                            self.type_to_string(&rhs_type),
                            self.type_to_string(&lhs_type)
                        ),
                        "Ensure the assigned value matches the destination variable's type.",
                    ).with_label(rhs.span(), "evaluated type here", true));
                }

                // Check arithmetic assignments
                if *op != AssignOp::Assign {
                    match &lhs_type {
                        Type::Primitive(PrimitiveType::Int, _) | Type::Primitive(PrimitiveType::Float, _) => {}
                        _ => {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Invalid compound assignment operator",
                                &self.filename,
                                "Compound operators (+=, -=, etc.) are only supported on numeric types.",
                                "Use regular assignment (=) or cast elements to integers or floats.",
                            ).with_label(*span, "invalid assignment operation", true));
                        }
                    }
                }
            }
            HirStmt::Expr(expr, _) => {
                self.check_expr(expr)?;
            }
            HirStmt::While { condition, body, span } => {
                let cond_type = self.check_expr(condition)?;
                if !self.is_boolean(&cond_type) {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Condition must evaluate to bool",
                        &self.filename,
                        format!("Expected boolean condition inside while statement, found `{}`.", self.type_to_string(&cond_type)),
                        "Modify the condition expression to evaluate to a boolean true/false.",
                    ).with_label(condition.span(), "non-boolean type", true));
                }
                self.check_expr(body)?;
            }
            HirStmt::Loop { body, .. } => {
                self.check_expr(body)?;
            }
            HirStmt::For { var_name, collection, body, span } => {
                let coll_type = self.check_expr(collection)?;
                
                // Get element type
                let elem_type = match &coll_type {
                    Type::Array(inner, _, _) => (**inner).clone(),
                    Type::Slice(inner, _) => (**inner).clone(),
                    Type::Generic(name, args, s) if name == "List" && !args.is_empty() => args[0].clone(),
                    _ => {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Cannot iterate over type",
                            &self.filename,
                            format!("For loops can only iterate over Arrays, Slices, or Lists. Found `{}`.", self.type_to_string(&coll_type)),
                            "Wrap the element in an array structure or convert it to a slice.",
                        ).with_label(collection.span(), "not iterable", true));
                    }
                };

                // Enter scope for loop body and register loop variable
                self.resolver.enter_scope();
                self.resolver.declare_local(
                    var_name.clone(),
                    SymbolKind::Variable { is_mut: false, ty: elem_type },
                    *span,
                )?;
                self.check_expr(body)?;
                self.resolver.exit_scope();
            }
            HirStmt::Return(val, span) => {
                self.has_return_statement = true;
                let val_type = if let Some(expr) = val {
                    self.check_expr(expr)?
                } else {
                    Type::None(*span)
                };

                if let Some(expected) = &self.current_return_type {
                    if !self.types_are_compatible(expected, &val_type) {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Type Mismatch in return statement",
                            &self.filename,
                            format!(
                                "Returning value of type `{}`, but function expected return type `{}`.",
                                self.type_to_string(&val_type),
                                self.type_to_string(expected)
                            ),
                            "Return a value that matches the function's return signature.",
                        ).with_label(*span, "mismatched return type", true));
                    }
                }
            }
            HirStmt::Break(_) => {}
            HirStmt::Continue(_) => {}
        }
        Ok(())
    }

    fn check_expr(&mut self, expr: &mut HirExpr) -> Result<Type, Diagnostic> {
        let span = expr.span();
        let resolved_type = match expr {
            HirExpr::IntLiteral(_, ty, _) => {
                *ty = Type::Primitive(PrimitiveType::Int, span);
                ty.clone()
            }
            HirExpr::FloatLiteral(_, ty, _) => {
                *ty = Type::Primitive(PrimitiveType::Float, span);
                ty.clone()
            }
            HirExpr::StringLiteral(_, ty, _) => {
                *ty = Type::Primitive(PrimitiveType::String, span);
                ty.clone()
            }
            HirExpr::CharLiteral(_, ty, _) => {
                *ty = Type::Primitive(PrimitiveType::Char, span);
                ty.clone()
            }
            HirExpr::BoolLiteral(_, ty, _) => {
                *ty = Type::Primitive(PrimitiveType::Bool, span);
                ty.clone()
            }
            HirExpr::NilLiteral(ty, _) => {
                *ty = Type::None(span);
                ty.clone()
            }
            HirExpr::Identifier(name, ty, span) => {
                let symbol = self.resolver.resolve(name, *span)?;
                let sym_type = match symbol {
                    SymbolKind::Variable { ty, .. } => ty,
                    SymbolKind::Function { .. } => Type::Custom(name.clone(), *span),
                    _ => Type::Custom(name.clone(), *span),
                };
                *ty = sym_type.clone();
                ty.clone()
            }
            HirExpr::Binary(op, lhs, rhs, ty, span) => {
                let lhs_type = self.check_expr(lhs)?;
                let rhs_type = self.check_expr(rhs)?;

                let is_unresolved = matches!(lhs_type, Type::None(_)) || matches!(rhs_type, Type::None(_));

                if !is_unresolved && !self.types_are_compatible(&lhs_type, &rhs_type) {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Type Mismatch in binary operation",
                        &self.filename,
                        format!("Operator requires matching types, found `{}` and `{}`.", self.type_to_string(&lhs_type), self.type_to_string(&rhs_type)),
                        "Convert or cast one of the operands to match the type of the other.",
                    ).with_label(*span, "invalid binary expression", true));
                }

                let out_type = match op {
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                        if matches!(lhs_type, Type::None(_)) { rhs_type } else { lhs_type }
                    }
                    BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                        Type::Primitive(PrimitiveType::Bool, *span)
                    }
                    BinaryOp::And | BinaryOp::Or => {
                        if !self.is_boolean(&lhs_type) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Logical operator requires boolean",
                                &self.filename,
                                "Logical operators (&&, ||) are only valid on boolean parameters.",
                                "Apply a comparison operator (like == or >) to produce a boolean value.",
                            ).with_label(*span, "invalid logical operation", true));
                        }
                        Type::Primitive(PrimitiveType::Bool, *span)
                    }
                    _ => lhs_type,
                };
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::Unary(op, inner, ty, span) => {
                let inner_type = self.check_expr(inner)?;
                let out_type = match op {
                    UnaryOp::Neg => {
                        match &inner_type {
                            Type::Primitive(PrimitiveType::Int, _) | Type::Primitive(PrimitiveType::Float, _) => inner_type,
                            _ => return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Unary negation requires numeric value",
                                &self.filename,
                                "Unary minus (-) requires a numeric type (int or float).",
                                "Remove the negation prefix or cast the expression to a numeric type.",
                            ).with_label(*span, "invalid negation", true)),
                        }
                    }
                    UnaryOp::Not => {
                        if !self.is_boolean(&inner_type) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Logical NOT requires boolean",
                                &self.filename,
                                "Logical NOT (!) requires a boolean expression.",
                                "Change the value to a boolean or apply a logical comparison first.",
                            ).with_label(*span, "invalid logic inversion", true));
                        }
                        inner_type
                    }
                };
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::Tuple(exprs, ty, span) => {
                let mut types = Vec::new();
                for e in exprs {
                    types.push(self.check_expr(e)?);
                }
                let out_type = Type::Tuple(types, *span);
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::Array(exprs, ty, span) => {
                let mut elem_type = Type::None(*span);
                if !exprs.is_empty() {
                    elem_type = self.check_expr(&mut exprs[0])?;
                    for e in exprs.iter_mut().skip(1) {
                        let t = self.check_expr(e)?;
                        if !self.types_are_compatible(&elem_type, &t) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Type Mismatch in array elements",
                                &self.filename,
                                "All array elements must be of the same type.",
                                "Ensure all array values are consistent or wrap them in an enum payload wrapper.",
                            ).with_label(*span, "mismatched array element types", true));
                        }
                    }
                }
                let out_type = Type::Array(Box::new(elem_type), exprs.len(), *span);
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::Block(stmts, yield_expr, ty, span) => {
                self.resolver.enter_scope();
                for stmt in stmts {
                    self.check_stmt(stmt)?;
                }
                let yield_type = if let Some(y) = yield_expr {
                    self.check_expr(y)?
                } else {
                    Type::None(*span)
                };
                self.resolver.exit_scope();
                *ty = yield_type.clone();
                ty.clone()
            }
            HirExpr::If(cond, then_br, else_br, ty, span) => {
                let cond_type = self.check_expr(cond)?;
                if !self.is_boolean(&cond_type) {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "If condition must evaluate to bool",
                        &self.filename,
                        "Expected boolean condition inside if statement.",
                        "Modify the expression inside the conditional parentheses to yield true/false.",
                    ).with_label(cond.span(), "not a boolean condition", true));
                }
                let then_type = self.check_expr(then_br)?;
                let mut final_type = then_type.clone();

                if let Some(e) = else_br {
                    let else_type = self.check_expr(e)?;
                    if !self.types_are_compatible(&then_type, &else_type) {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Mismatched types in if-else branches",
                            &self.filename,
                            format!("If branch yields `{}`, but else branch yields `{}`.", self.type_to_string(&then_type), self.type_to_string(&else_type)),
                            "Ensure both branch executions yield equivalent types.",
                        ).with_label(*span, "mismatched branches", true));
                    }
                    final_type = then_type;
                }

                *ty = final_type.clone();
                ty.clone()
            }
            HirExpr::Match(val, arms, ty, span) => {
                let val_type = self.check_expr(val)?;
                
                // Enforce pattern exhaustiveness validation
                self.check_match_exhaustiveness(&val_type, arms, *span)?;

                let mut arm_type = Type::None(*span);
                if !arms.is_empty() {
                    self.resolver.enter_scope();
                    // Bind pattern variables
                    self.bind_pattern_variables(&arms[0].pattern, &val_type)?;
                    arm_type = self.check_expr(&mut arms[0].body)?;
                    self.resolver.exit_scope();

                    for arm in arms.iter_mut().skip(1) {
                        self.resolver.enter_scope();
                        self.bind_pattern_variables(&arm.pattern, &val_type)?;
                        let t = self.check_expr(&mut arm.body)?;
                        self.resolver.exit_scope();

                        if !self.types_are_compatible(&arm_type, &t) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Mismatched match arm types",
                                &self.filename,
                                "All match arm body expressions must return compatible types.",
                                "Verify that every match branch returns values of the same type.",
                            ).with_label(*span, "mismatched match branch types", true));
                        }
                    }
                }

                *ty = arm_type.clone();
                ty.clone()
            }
            HirExpr::Call(callee, args, ty, span) => {
                // Check if calling collection built-in methods (desugared queries)
                if let HirExpr::MemberAccess(base, method_name, _, m_span) = &**callee {
                    let base_type = self.check_expr(&mut *base.clone())?; // clone box for inspection
                    if self.is_collection(&base_type) {
                        // Resolve built-in collection methods directly
                        let ret_type = self.check_collection_builtin_call(&base_type, method_name, args, *m_span)?;
                        *ty = ret_type.clone();
                        return Ok(ret_type);
                    } else if let Type::Custom(actor_name, _) = &base_type {
                        if actor_name == "Module" {
                            let ret_type = Type::None(*span);
                            *ty = ret_type.clone();
                            return Ok(ret_type);
                        }
                        let symbol = self.resolver.resolve(actor_name, *m_span)?;
                        if let SymbolKind::Actor { methods, .. } = symbol {
                            if let Some((params, ret_type, _async)) = methods.get(method_name) {
                                // Validate actor method call argument count and types
                                let mut adjusted_params = params.clone();
                                if !adjusted_params.is_empty() && (
                                    matches!(adjusted_params[0], Type::None(_)) ||
                                    self.type_to_string(&adjusted_params[0]) == "Self" || 
                                    self.type_to_string(&adjusted_params[0]) == *actor_name
                                ) {
                                    adjusted_params.remove(0);
                                }

                                if args.len() != adjusted_params.len() {
                                    return Err(Diagnostic::new(
                                        ErrorCode::E0101,
                                        "Actor method argument count mismatch",
                                        &self.filename,
                                        format!("Actor method `{}` expects {} arguments, found {}.", method_name, adjusted_params.len(), args.len()),
                                        "Verify arguments matched signature parameters.",
                                    ).with_label(*span, "invalid arguments", true));
                                }

                                for (idx, arg) in args.iter_mut().enumerate() {
                                    let arg_type = self.check_expr(arg)?;
                                    let expected = &adjusted_params[idx];
                                    if !self.types_are_compatible(expected, &arg_type) {
                                        return Err(Diagnostic::new(
                                            ErrorCode::E0101,
                                            "Actor method argument type mismatch",
                                            &self.filename,
                                            format!("Expected parameter type `{}`, found `{}`.", self.type_to_string(expected), self.type_to_string(&arg_type)),
                                            "Provide matching argument type.",
                                        ).with_label(arg.span(), "invalid type", true));
                                    }
                                }

                                *ty = ret_type.clone();
                                return Ok(ret_type.clone());
                            }
                        }
                    } else if method_name == "compare" {
                        if !args.is_empty() {
                            let other_type = self.check_expr(&mut args[0])?;
                            if !self.types_are_compatible(&base_type, &other_type) {
                                return Err(Diagnostic::new(
                                    ErrorCode::E0101,
                                    "Type Mismatch in compare call",
                                    &self.filename,
                                    format!("compare expects argument of type `{}`, found `{}`.", self.type_to_string(&base_type), self.type_to_string(&other_type)),
                                    "Provide a matching type operand to compare against.",
                                ).with_label(args[0].span(), "invalid type here", true));
                            }
                        }
                        let ret_type = Type::Primitive(PrimitiveType::Int, *m_span);
                        *ty = ret_type.clone();
                        return Ok(ret_type);
                    }
                }

                let callee_type = self.check_expr(callee)?;
                
                // For a function call, resolve parameter types
                let mut name = String::new();
                let (params, return_type) = match &callee_type {
                    Type::None(_) => {
                        // Allow calling undefined member methods or module methods
                        (vec![], Type::None(*span))
                    }
                    Type::Custom(cname, _) => {
                        name = cname.clone();
                        let symbol = self.resolver.resolve(cname, *span)?;
                        match symbol {
                            SymbolKind::Function { params, return_type, .. } => (params, return_type),
                            SymbolKind::Actor { .. } => {
                                // Calling Actor(arg) constructs a new actor instance, returns self type
                                (vec![], Type::Custom(cname.clone(), *span))
                            }
                            _ => {
                                return Err(Diagnostic::new(
                                    ErrorCode::E0101,
                                    "Callee is not callable",
                                    &self.filename,
                                    format!("Type `{}` cannot be called as a function.", cname),
                                    "Provide a valid function, method, or constructor call target.",
                                ).with_label(callee.span(), "not a function", true));
                            }
                        }
                    }
                    _ => {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Callee is not callable",
                            &self.filename,
                            "Expression is not callable as a function.",
                            "Provide a valid function reference or variable.",
                        ).with_label(callee.span(), "not callable", true));
                    }
                };

                // Validate argument count and types
                let is_variadic = name == "print" || name == "println" || name == "Some" || name == "Ok" || name == "Err";
                if !is_variadic && args.len() != params.len() && !params.is_empty() {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Argument count mismatch",
                        &self.filename,
                        format!("Function call expected {} arguments, found {}.", params.len(), args.len()),
                        "Adjust function call parameters to match its defined parameter signatures.",
                    ).with_label(*span, "invalid call arguments", true));
                }

                for (idx, arg) in args.iter_mut().enumerate() {
                    let arg_type = self.check_expr(arg)?;
                    if idx < params.len() {
                        let expected = &params[idx];
                        if !is_variadic && !self.types_are_compatible(expected, &arg_type) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Argument type mismatch",
                                &self.filename,
                                format!("Expected argument of type `{}`, found `{}`.", self.type_to_string(expected), self.type_to_string(&arg_type)),
                                "Pass a compatible argument type to the function call.",
                            ).with_label(arg.span(), "invalid type here", true));
                        }
                    }
                }

                *ty = return_type.clone();
                ty.clone()
            }
            HirExpr::MemberAccess(base, field, ty, span) => {
                let base_type = self.check_expr(base)?;
                
                let field_type = match &base_type {
                    Type::Custom(struct_name, _) if struct_name == "Module" => {
                        Type::None(*span)
                    }
                    Type::Custom(struct_name, _) => {
                        let mut name = struct_name.clone();
                        if name == "Self" {
                            if let Some(actor) = &self.current_actor {
                                name = actor.clone();
                            }
                        }
                        let symbol = self.resolver.resolve(&name, *span)?;
                        match symbol {
                            SymbolKind::Struct { fields } => {
                                if let Some(f_type) = fields.get(field) {
                                    f_type.clone()
                                } else {
                                    return Err(Diagnostic::new(
                                        ErrorCode::E0104,
                                        "Field not found",
                                        &self.filename,
                                        format!("Struct `{}` does not contain a field named `{}`.", struct_name, field),
                                        "Check field spelling or verify the struct definition in its defining source file.",
                                    ).with_label(*span, "unknown field access", true));
                                }
                            }
                            SymbolKind::Actor { fields, methods } => {
                                if let Some(f_type) = fields.get(field) {
                                    f_type.clone()
                                } else if let Some((_params, _ret_type, _async)) = methods.get(field) {
                                    // Resolving actor method as function type placeholder
                                    Type::None(*span)
                                } else {
                                    return Err(Diagnostic::new(
                                        ErrorCode::E0104,
                                        "Member not found inside actor",
                                        &self.filename,
                                        format!("Actor `{}` does not contain a field or method named `{}`.", struct_name, field),
                                        "Check spelling or verify the actor definition declarations.",
                                    ).with_label(*span, "unknown actor member access", true));
                                }
                            }
                            SymbolKind::Enum { variants } => {
                                if variants.contains_key(field) {
                                    Type::None(*span)
                                } else {
                                    return Err(Diagnostic::new(
                                        ErrorCode::E0104,
                                        "Variant not found in enum",
                                        &self.filename,
                                        format!("Enum `{}` does not contain variant `{}`.", struct_name, field),
                                        "Verify spelling of the enum variant name.",
                                    ).with_label(*span, "unknown variant", true));
                                }
                            }
                            _ => {
                                return Err(Diagnostic::new(
                                    ErrorCode::E0101,
                                    "Cannot access fields on custom type",
                                    &self.filename,
                                    format!("Type `{}` does not have fields.", struct_name),
                                    "Ensure you are referencing a struct or actor object variable.",
                                ).with_label(base.span(), "not a struct or actor", true));
                            }
                        }
                    }
                    _ => {
                        // Allow basic collections methods or return None
                        if field == "len" {
                            Type::Primitive(PrimitiveType::Int, *span)
                        } else {
                            Type::None(*span)
                        }
                    }
                };

                *ty = field_type.clone();
                ty.clone()
            }
            HirExpr::Index(base, index, ty, span) => {
                let base_type = self.check_expr(base)?;
                let idx_type = self.check_expr(index)?;

                match &idx_type {
                    Type::Primitive(PrimitiveType::Int, _) | Type::Primitive(PrimitiveType::Uint, _) => {}
                    _ => {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Array index must be integer type",
                            &self.filename,
                            format!("Index evaluates to type `{}`, but integers are required.", self.type_to_string(&idx_type)),
                            "Pass a valid integer or index variable inside brackets.",
                        ).with_label(index.span(), "invalid index type", true));
                    }
                }

                let elem_type = match &base_type {
                    Type::Array(inner, _, _) => (**inner).clone(),
                    Type::Slice(inner, _) => (**inner).clone(),
                    Type::Generic(name, args, _) if name == "List" && !args.is_empty() => args[0].clone(),
                    _ => {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Cannot index non-array type",
                            &self.filename,
                            format!("Indexing operation is invalid on type `{}`.", self.type_to_string(&base_type)),
                            "Ensure the base variable is an Array, Slice, or List.",
                        ).with_label(base.span(), "not indexable", true));
                    }
                };

                *ty = elem_type.clone();
                ty.clone()
            }
            HirExpr::Try(inner, ty, span) => {
                let inner_type = self.check_expr(inner)?;
                // Returns the success value type wrapped inside Option/Result
                let ok_type = match &inner_type {
                    Type::Generic(name, args, _) if (name == "Result" || name == "Option") && !args.is_empty() => {
                        args[0].clone()
                    }
                    _ => inner_type,
                };
                *ty = ok_type.clone();
                ty.clone()
            }
            HirExpr::Await(inner, ty, span) => {
                let inner_type = self.check_expr(inner)?;
                // Resolves async task type. For simplicity, returns inner type
                *ty = inner_type.clone();
                ty.clone()
            }
             HirExpr::Catch { expr, error_var, fallback, ty, span } => {
                let expr_type = self.check_expr(expr)?;
                
                self.resolver.enter_scope();
                if let Some(var) = error_var {
                    // Register error variable as string payload
                    self.resolver.declare_local(
                        var.clone(),
                        SymbolKind::Variable { is_mut: false, ty: Type::Primitive(PrimitiveType::String, *span) },
                        *span,
                    )?;
                }
                let fallback_type = self.check_expr(fallback)?;
                self.resolver.exit_scope();

                let mut expected_type = expr_type.clone();
                if let Type::Generic(ref name, ref args, _) = expr_type {
                    if (name == "Option" || name == "Result") && !args.is_empty() {
                        expected_type = args[0].clone();
                    }
                }

                if !self.types_are_compatible(&expected_type, &fallback_type) {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Type Mismatch in catch expression",
                        &self.filename,
                        format!("Expression yields inner type `{}`, but fallback yields `{}`.", self.type_to_string(&expected_type), self.type_to_string(&fallback_type)),
                        "Modify fallback block return values to match the expected type.",
                    ).with_label(*span, "invalid catch block", true));
                }

                *ty = expected_type.clone();
                ty.clone()
            }
            HirExpr::Closure { params, body, ty, span } => {
                self.resolver.enter_scope();
                let mut param_types = Vec::new();
                for (name, is_mut, p_ty) in params {
                    param_types.push(p_ty.clone());
                    self.resolver.declare_local(
                        name.clone(),
                        SymbolKind::Variable { is_mut: *is_mut, ty: p_ty.clone() },
                        *span,
                    )?;
                }
                let body_type = self.check_expr(body)?;
                self.resolver.exit_scope();

                // Closure maps to Type::Generic placeholder
                let out_type = Type::Generic(
                    "fn".to_string(),
                    vec![Type::Tuple(param_types, *span), body_type],
                    *span,
                );
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::StructInit { name, fields, ty, span } => {
                let symbol = self.resolver.resolve(name, *span)?;
                let struct_fields = match symbol {
                    SymbolKind::Struct { fields } => fields,
                    SymbolKind::Actor { fields, .. } => fields,
                    _ => {
                        return Err(Diagnostic::new(
                            ErrorCode::E0101,
                            "Not a struct type",
                            &self.filename,
                            format!("Identifier `{}` is not a declared struct definition.", name),
                            "Verify the spelling or define the struct type first.",
                        ).with_label(*span, "invalid struct init", true));
                    }
                };

                // Validate that all struct fields are initialized with matching types
                for (fname, fval) in fields {
                    let fval_type = self.check_expr(fval)?;
                    if let Some(expected_type) = struct_fields.get(fname) {
                        if !self.types_are_compatible(expected_type, &fval_type) {
                            return Err(Diagnostic::new(
                                ErrorCode::E0101,
                                "Struct field type mismatch",
                                &self.filename,
                                format!("Field `{}` expects type `{}`, found `{}`.", fname, self.type_to_string(expected_type), self.type_to_string(&fval_type)),
                                "Initialize the field with a value matching its struct type signature.",
                            ).with_label(fval.span(), "invalid field type", true));
                        }
                    } else {
                        return Err(Diagnostic::new(
                            ErrorCode::E0104,
                            "Field not found in struct definition",
                            &self.filename,
                            format!("Struct `{}` does not contain a field named `{}`.", name, fname),
                            "Remove the field from initialization or add it to the struct declaration.",
                        ).with_label(fval.span(), "unknown field", true));
                    }
                }

                let out_type = Type::Custom(name.clone(), *span);
                *ty = out_type.clone();
                ty.clone()
            }
            HirExpr::Mut(inner, ty, span) => {
                let inner_type = self.check_expr(inner)?;
                *ty = inner_type.clone();
                ty.clone()
            }
        };
        Ok(resolved_type)
    }

    // Checking built-in methods on collections: first, filter, sort_by, remove_by, update_by
    fn check_collection_builtin_call(
        &mut self,
        coll_type: &Type,
        method: &str,
        args: &mut [HirExpr],
        span: Span,
    ) -> Result<Type, Diagnostic> {
        let elem_type = match coll_type {
            Type::Array(inner, _, _) => (**inner).clone(),
            Type::Slice(inner, _) => (**inner).clone(),
            Type::Generic(name, args, _) if name == "List" && !args.is_empty() => args[0].clone(),
            _ => Type::None(span),
        };

        match method {
            "first" => {
                Ok(Type::Generic("Option".to_string(), vec![elem_type], span))
            }
            "filter" => {
                // Expects closure argument T -> bool
                if !args.is_empty() {
                    let closure = &mut args[0];
                    if let HirExpr::Closure { params, body, .. } = closure {
                        // Set parameter types of filter closure
                        if !params.is_empty() {
                            params[0].2 = elem_type.clone();
                        }
                    }
                    self.check_expr(closure)?;
                }
                Ok(coll_type.clone())
            }
            "sort_by" => {
                // Expects closure argument (T, T) -> int
                if !args.is_empty() {
                    let closure = &mut args[0];
                    if let HirExpr::Closure { params, body, .. } = closure {
                        for p in params.iter_mut() {
                            p.2 = elem_type.clone();
                        }
                    }
                    self.check_expr(closure)?;
                }
                Ok(Type::None(span))
            }
            "remove_by" => {
                // Expects closure argument T -> bool
                if !args.is_empty() {
                    let closure = &mut args[0];
                    if let HirExpr::Closure { params, .. } = closure {
                        if !params.is_empty() {
                            params[0].2 = elem_type.clone();
                        }
                    }
                    self.check_expr(closure)?;
                }
                Ok(Type::None(span))
            }
            "update_by" => {
                // Expects two closures: filter (T -> bool) and update (mut T -> nil)
                if args.len() >= 2 {
                    let filter_cl = &mut args[0];
                    if let HirExpr::Closure { params, .. } = filter_cl {
                        if !params.is_empty() {
                            params[0].2 = elem_type.clone();
                        }
                    }
                    self.check_expr(filter_cl)?;

                    let update_cl = &mut args[1];
                    if let HirExpr::Closure { params, .. } = update_cl {
                        if !params.is_empty() {
                            params[0].2 = elem_type.clone();
                        }
                    }
                    self.check_expr(update_cl)?;
                }
                Ok(Type::None(span))
            }
            _ => Ok(Type::None(span)),
        }
    }

    fn check_mutability_path(&self, expr: &HirExpr) -> Result<(), Diagnostic> {
        let span = expr.span();
        match expr {
            HirExpr::Identifier(name, _, _) => {
                let symbol = self.resolver.resolve(name, span)?;
                if let SymbolKind::Variable { is_mut, .. } = symbol {
                    if !is_mut {
                        return Err(Diagnostic::new(
                            ErrorCode::E0024,
                            format!("Cannot assign to immutable variable `{}`", name),
                            &self.filename,
                            format!("Variable `{}` is defined here as immutable.", name),
                            "Add the `mut` keyword to the variable declaration, e.g. let mut count = 10",
                        ).with_label(span, "cannot assign to immutable variable", true));
                    }
                }
            }
            HirExpr::MemberAccess(base, _, _, _) => {
                self.check_mutability_path(base)?;
            }
            HirExpr::Index(base, _, _, _) => {
                self.check_mutability_path(base)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn check_match_exhaustiveness(&self, val_type: &Type, arms: &[HirMatchArm], span: Span) -> Result<(), Diagnostic> {
        let mut has_wildcard = false;
        let mut matched_variants = std::collections::HashSet::new();

        for arm in arms {
            match &arm.pattern {
                Pattern::Wildcard(_) => has_wildcard = true,
                Pattern::Identifier(name, _) if name == "_" => has_wildcard = true,
                Pattern::EnumVariant(var_name, _, _) => {
                    matched_variants.insert(var_name.clone());
                }
                _ => {}
            }
        }

        if has_wildcard {
            return Ok(());
        }

        // If matched type is enum, verify all variants are covered
        if let Type::Custom(name, _) = val_type {
            if let Ok(SymbolKind::Enum { variants }) = self.resolver.resolve(name, span) {
                let mut missing = Vec::new();
                for var_name in variants.keys() {
                    if !matched_variants.contains(var_name) {
                        missing.push(var_name.clone());
                    }
                }
                if !missing.is_empty() {
                    return Err(Diagnostic::new(
                        ErrorCode::E0101,
                        "Non-exhaustive pattern match",
                        &self.filename,
                        format!("Match expression is not exhaustive. Missing enum variant handlers: {}.", missing.join(", ")),
                        "Add match arms addressing the missing variants, or supply a wildcard `_` fallback arm.",
                    ).with_label(span, "exhaustive checking failed", true));
                }
            }
        }
        Ok(())
    }

    fn bind_pattern_variables(&mut self, pattern: &Pattern, val_type: &Type) -> Result<(), Diagnostic> {
        match pattern {
            Pattern::Identifier(name, span) => {
                if name != "_" {
                    self.resolver.declare_local(
                        name.clone(),
                        SymbolKind::Variable { is_mut: false, ty: val_type.clone() },
                        *span,
                    )?;
                }
            }
            Pattern::EnumVariant(var_name, sub_patterns, span) => {
                if let Type::Custom(enum_name, _) = val_type {
                    if let Ok(SymbolKind::Enum { variants }) = self.resolver.resolve(enum_name, *span) {
                        if let Some(payload_types) = variants.get(var_name) {
                            if let Some(subs) = sub_patterns {
                                for (idx, sub) in subs.iter().enumerate() {
                                    if idx < payload_types.len() {
                                        self.bind_pattern_variables(sub, &payload_types[idx])?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    // Type Compatibility Checks
    fn types_are_compatible(&self, expected: &Type, actual: &Type) -> bool {
        let mut expected = expected.clone();
        let mut actual = actual.clone();

        if let Type::Custom(name, span) = &expected {
            if name == "Self" {
                if let Some(actor) = &self.current_actor {
                    expected = Type::Custom(actor.clone(), *span);
                }
            }
        }
        if let Type::Custom(name, span) = &actual {
            if name == "Self" {
                if let Some(actor) = &self.current_actor {
                    actual = Type::Custom(actor.clone(), *span);
                }
            }
        }

        if let Type::None(_) = expected {
            return true;
        }
        if let Type::None(_) = actual {
            return true;
        }

        match (&expected, &actual) {
            (Type::None(_), Type::None(_)) => true,
            (Type::Primitive(p1, _), Type::Primitive(p2, _)) => p1 == p2,
            (Type::Custom(n1, _), Type::Custom(n2, _)) => n1 == n2,
            (Type::Array(t1, s1, _), Type::Array(t2, s2, _)) => s1 == s2 && self.types_are_compatible(t1, t2),
            (Type::Slice(t1, _), Type::Slice(t2, _)) => self.types_are_compatible(t1, t2),
            (Type::Tuple(v1, _), Type::Tuple(v2, _)) => {
                if v1.len() != v2.len() {
                    return false;
                }
                v1.iter().zip(v2.iter()).all(|(a, b)| self.types_are_compatible(a, b))
            }
            (Type::Generic(n1, args1, _), Type::Generic(n2, args2, _)) => {
                if n1 != n2 {
                    return false;
                }
                if args1.is_empty() || args2.is_empty() {
                    return true;
                }
                if args1.len() != args2.len() {
                    return false;
                }
                args1.iter().zip(args2.iter()).all(|(a, b)| self.types_are_compatible(a, b))
            }
            // Fallback for custom type parameter generics lookup E.g. Result[nil, string]
            (Type::Generic(n1, _, _), Type::Custom(n2, _)) => n1 == n2,
            (Type::Custom(n1, _), Type::Generic(n2, _, _)) => n1 == n2,
            _ => false,
        }
    }

    fn is_boolean(&self, ty: &Type) -> bool {
        matches!(ty, Type::Primitive(PrimitiveType::Bool, _))
    }

    fn is_collection(&self, ty: &Type) -> bool {
        match ty {
            Type::Array(_, _, _) | Type::Slice(_, _) => true,
            Type::Generic(name, _, _) => name == "List",
            _ => false,
        }
    }

    fn type_to_string(&self, ty: &Type) -> String {
        match ty {
            Type::Primitive(p, _) => format!("{:?}", p).to_lowercase(),
            Type::Custom(name, _) => name.clone(),
            Type::Generic(name, args, _) => {
                let arg_strs: Vec<String> = args.iter().map(|a| self.type_to_string(a)).collect();
                format!("{}[{}]", name, arg_strs.join(", "))
            }
            Type::Array(inner, size, _) => format!("[{}; {}]", self.type_to_string(inner), size),
            Type::Slice(inner, _) => format!("[{}]", self.type_to_string(inner)),
            Type::Tuple(types, _) => {
                let t_strs: Vec<String> = types.iter().map(|t| self.type_to_string(t)).collect();
                format!("({})", t_strs.join(", "))
            }
            Type::None(_) => "nil".to_string(),
        }
    }
}
