use crate::ast::{Program, Item, Stmt, Expr, Type, AssignOp};
use crate::hir::{
    HirProgram, HirItem, HirStmt, HirExpr, HirMatchArm, HirStructField, HirEnumVariant, HirFunction, HirParam
};
use crate::token::Span;

pub fn lower_program(prog: &Program) -> HirProgram {
    let mut items = Vec::new();
    for item in &prog.items {
        items.push(lower_item(item));
    }
    HirProgram { items }
}

fn placeholder_type(span: Span) -> Type {
    Type::None(span)
}

fn lower_item(item: &Item) -> HirItem {
    match item {
        Item::Import { path, alias, span, .. } => HirItem::Import(path.clone(), alias.clone(), *span),
        Item::Fn { name, is_async, is_export, params, return_type, body, span } => {
            let mut hir_params = Vec::new();
            for param in params {
                hir_params.push(HirParam {
                    name: param.name.clone(),
                    is_mut: param.is_mut,
                    is_inout: param.is_inout,
                    ty: param.ty.clone(),
                    span: param.span,
                });
            }
            HirItem::Fn(HirFunction {
                name: name.clone(),
                is_export: *is_export,
                is_async: *is_async,
                params: hir_params,
                return_type: return_type.clone().unwrap_or_else(|| placeholder_type(*span)),
                body: lower_block_to_expr(body, *span),
                span: *span,
            })
        }
        Item::Struct { name, is_export, fields, span } => {
            let mut hir_fields = Vec::new();
            for field in fields {
                hir_fields.push(HirStructField {
                    name: field.name.clone(),
                    is_mut: field.is_mut,
                    ty: field.ty.clone(),
                    span: field.span,
                });
            }
            HirItem::Struct {
                name: name.clone(),
                is_export: *is_export,
                fields: hir_fields,
                span: *span,
            }
        }
        Item::Enum { name, is_export, variants, span } => {
            let mut hir_variants = Vec::new();
            for var in variants {
                hir_variants.push(HirEnumVariant {
                    name: var.name.clone(),
                    types: var.payload.clone().unwrap_or_default(),
                    span: var.span,
                });
            }
            HirItem::Enum {
                name: name.clone(),
                is_export: *is_export,
                variants: hir_variants,
                span: *span,
            }
        }
        Item::Actor { name, is_export, fields, methods, span } => {
            let mut hir_fields = Vec::new();
            for field in fields {
                hir_fields.push(HirStructField {
                    name: field.name.clone(),
                    is_mut: field.is_mut,
                    ty: field.ty.clone(),
                    span: field.span,
                });
            }
            let mut hir_methods = Vec::new();
            for method in methods {
                if let Item::Fn { name: m_name, is_async: m_async, is_export: m_export, params: m_params, return_type: m_ret, body: m_body, span: m_span } = method {
                    let mut hir_params = Vec::new();
                    for param in m_params {
                        hir_params.push(HirParam {
                            name: param.name.clone(),
                            is_mut: param.is_mut,
                            is_inout: param.is_inout,
                            ty: param.ty.clone(),
                            span: param.span,
                        });
                    }
                    hir_methods.push(HirFunction {
                        name: m_name.clone(),
                        is_export: *m_export,
                        is_async: *m_async,
                        params: hir_params,
                        return_type: m_ret.clone().unwrap_or_else(|| placeholder_type(*m_span)),
                        body: lower_block_to_expr(m_body, *m_span),
                        span: *m_span,
                    });
                }
            }
            HirItem::Actor {
                name: name.clone(),
                is_export: *is_export,
                fields: hir_fields,
                methods: hir_methods,
                span: *span,
            }
        }
    }
}

fn lower_stmt(stmt: &Stmt) -> HirStmt {
    match stmt {
        Stmt::Let { name, is_mut, ty, value, span } => {
            let hir_value = value.as_ref().map(lower_expr);
            HirStmt::Let {
                name: name.clone(),
                is_mut: *is_mut,
                ty: ty.clone().unwrap_or_else(|| placeholder_type(*span)),
                init: hir_value,
                span: *span,
            }
        }
        Stmt::Assign { target, op, value, span } => {
            HirStmt::Assign {
                lhs: lower_expr(target),
                op: op.clone(),
                rhs: lower_expr(value),
                span: *span,
            }
        }
        Stmt::Expr(expr, span) => HirStmt::Expr(lower_expr(expr), *span),
        Stmt::While { condition, body, span } => {
            let hir_body = lower_block_to_expr(body, *span);
            HirStmt::While {
                condition: lower_expr(condition),
                body: hir_body,
                span: *span,
            }
        }
        Stmt::Loop { body, span } => {
            let hir_body = lower_block_to_expr(body, *span);
            HirStmt::Loop {
                body: hir_body,
                span: *span,
            }
        }
        Stmt::For { var_name, collection, body, span } => {
            let hir_body = lower_block_to_expr(body, *span);
            HirStmt::For {
                var_name: var_name.clone(),
                collection: lower_expr(collection),
                body: hir_body,
                span: *span,
            }
        }
        Stmt::Return(val, span) => HirStmt::Return(val.as_ref().map(lower_expr), *span),
        Stmt::Break(span) => HirStmt::Break(*span),
        Stmt::Continue(span) => HirStmt::Continue(*span),

        // === DESUGARING INTENT-FIRST QUERY STATEMENTS ===
        
        // sort <collection> by <field> asc|desc
        // Desugars to: <collection>.sort_by(|a, b| b.<field>.compare(a.<field>)) (or reversed if asc)
        Stmt::Sort { collection, by_field, descending, span } => {
            let hir_coll = lower_expr(collection);

            // Construct sort_by closure arguments: |a, b|
            let params = vec![
                ("a".to_string(), false, placeholder_type(*span)),
                ("b".to_string(), false, placeholder_type(*span)),
            ];

            let body_expr = if let Some(field) = by_field {
                // If sorting by field: b.field.compare(a.field)
                let first_var = if *descending { "b" } else { "a" };
                let second_var = if *descending { "a" } else { "b" };

                // first_var.field
                let first_access = HirExpr::MemberAccess(
                    Box::new(HirExpr::Identifier(first_var.to_string(), placeholder_type(*span), *span)),
                    field.clone(),
                    placeholder_type(*span),
                    *span,
                );
                // second_var.field
                let second_access = HirExpr::MemberAccess(
                    Box::new(HirExpr::Identifier(second_var.to_string(), placeholder_type(*span), *span)),
                    field.clone(),
                    placeholder_type(*span),
                    *span,
                );

                // first_access.compare(second_access)
                let compare_access = HirExpr::MemberAccess(
                    Box::new(first_access),
                    "compare".to_string(),
                    placeholder_type(*span),
                    *span,
                );

                HirExpr::Call(
                    Box::new(compare_access),
                    vec![second_access],
                    placeholder_type(*span),
                    *span,
                )
            } else {
                // If sorting elements directly: a.compare(b) (or b.compare(a) for desc)
                let first_var = if *descending { "b" } else { "a" };
                let second_var = if *descending { "a" } else { "b" };

                let first_access = HirExpr::Identifier(first_var.to_string(), placeholder_type(*span), *span);
                let second_access = HirExpr::Identifier(second_var.to_string(), placeholder_type(*span), *span);

                let compare_access = HirExpr::MemberAccess(
                    Box::new(first_access),
                    "compare".to_string(),
                    placeholder_type(*span),
                    *span,
                );

                HirExpr::Call(
                    Box::new(compare_access),
                    vec![second_access],
                    placeholder_type(*span),
                    *span,
                )
            };

            let closure = HirExpr::Closure {
                params,
                body: Box::new(body_expr),
                ty: placeholder_type(*span),
                span: *span,
            };

            // Call sort_by on collection
            let method_access = HirExpr::MemberAccess(
                Box::new(hir_coll),
                "sort_by".to_string(),
                placeholder_type(*span),
                *span,
            );

            let sort_call = HirExpr::Call(
                Box::new(method_access),
                vec![closure],
                placeholder_type(*span),
                *span,
            );

            HirStmt::Expr(sort_call, *span)
        }

        // remove <collection> where <condition>
        // Desugars to: <collection>.remove_by(|var_name| <condition>)
        Stmt::Remove { collection, var_name, condition, span } => {
            let hir_coll = lower_expr(collection);
            
            // Closure: |var_name| condition
            let params = vec![(var_name.clone(), false, placeholder_type(*span))];
            let hir_cond = lower_expr(condition);
            let closure = HirExpr::Closure {
                params,
                body: Box::new(hir_cond),
                ty: placeholder_type(*span),
                span: *span,
            };

            // Call remove_by on collection
            let method_access = HirExpr::MemberAccess(
                Box::new(hir_coll),
                "remove_by".to_string(),
                placeholder_type(*span),
                *span,
            );

            let remove_call = HirExpr::Call(
                Box::new(method_access),
                vec![closure],
                placeholder_type(*span),
                *span,
            );

            HirStmt::Expr(remove_call, *span)
        }

        // update <collection> where <condition> set <assignments>
        // Desugars to: <collection>.update_by(|var_name| <condition>, |mut var_name| { var_name.field = val })
        Stmt::Update { collection, var_name, condition, assignments, span } => {
            let hir_coll = lower_expr(collection);

            // Filter closure: |var_name| condition
            let filter_params = vec![(var_name.clone(), false, placeholder_type(*span))];
            let filter_closure = HirExpr::Closure {
                params: filter_params,
                body: Box::new(lower_expr(condition)),
                ty: placeholder_type(*span),
                span: *span,
            };

            // Update closure: |mut var_name| { var_name.field = val; ... }
            let update_params = vec![(var_name.clone(), true, placeholder_type(*span))];
            
            // Build body statements for update closure
            let mut stmts = Vec::new();
            for (field, val_expr) in assignments {
                let target = HirExpr::MemberAccess(
                    Box::new(HirExpr::Identifier(var_name.clone(), placeholder_type(*span), *span)),
                    field.clone(),
                    placeholder_type(*span),
                    *span,
                );
                stmts.push(HirStmt::Assign {
                    lhs: target,
                    op: AssignOp::Assign,
                    rhs: lower_expr(val_expr),
                    span: *span,
                });
            }

            let update_body = HirExpr::Block(stmts, None, placeholder_type(*span), *span);
            let update_closure = HirExpr::Closure {
                params: update_params,
                body: Box::new(update_body),
                ty: placeholder_type(*span),
                span: *span,
            };

            // Call update_by on collection
            let method_access = HirExpr::MemberAccess(
                Box::new(hir_coll),
                "update_by".to_string(),
                placeholder_type(*span),
                *span,
            );

            let update_call = HirExpr::Call(
                Box::new(method_access),
                vec![filter_closure, update_closure],
                placeholder_type(*span),
                *span,
            );

            HirStmt::Expr(update_call, *span)
        }
    }
}

pub fn lower_expr(expr: &Expr) -> HirExpr {
    match expr {
        Expr::Identifier(name, span) => {
            HirExpr::Identifier(name.clone(), placeholder_type(*span), *span)
        }
        Expr::IntLiteral(val, span) => {
            HirExpr::IntLiteral(*val, placeholder_type(*span), *span)
        }
        Expr::FloatLiteral(val, span) => {
            HirExpr::FloatLiteral(*val, placeholder_type(*span), *span)
        }
        Expr::StringLiteral(val, span) => {
            HirExpr::StringLiteral(val.clone(), placeholder_type(*span), *span)
        }
        Expr::CharLiteral(val, span) => {
            HirExpr::CharLiteral(*val, placeholder_type(*span), *span)
        }
        Expr::BoolLiteral(val, span) => {
            HirExpr::BoolLiteral(*val, placeholder_type(*span), *span)
        }
        Expr::NilLiteral(span) => {
            HirExpr::NilLiteral(placeholder_type(*span), *span)
        }
        Expr::Binary(op, lhs, rhs, span) => {
            HirExpr::Binary(
                op.clone(),
                Box::new(lower_expr(lhs)),
                Box::new(lower_expr(rhs)),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Unary(op, inner, span) => {
            HirExpr::Unary(
                op.clone(),
                Box::new(lower_expr(inner)),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Tuple(exprs, span) => {
            let mut hir_exprs = Vec::new();
            for e in exprs {
                hir_exprs.push(lower_expr(e));
            }
            HirExpr::Tuple(hir_exprs, placeholder_type(*span), *span)
        }
        Expr::Array(exprs, span) => {
            let mut hir_exprs = Vec::new();
            for e in exprs {
                hir_exprs.push(lower_expr(e));
            }
            HirExpr::Array(hir_exprs, placeholder_type(*span), *span)
        }
        Expr::Block(stmts, yield_expr, span) => {
            let mut hir_stmts = Vec::new();
            for s in stmts {
                hir_stmts.push(lower_stmt(s));
            }
            let hir_yield = yield_expr.as_ref().map(|y| Box::new(lower_expr(y)));
            HirExpr::Block(hir_stmts, hir_yield, placeholder_type(*span), *span)
        }
        Expr::If(cond, then_br, else_br, span) => {
            HirExpr::If(
                Box::new(lower_expr(cond)),
                Box::new(lower_expr(then_br)),
                else_br.as_ref().map(|e| Box::new(lower_expr(e))),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Match(val, arms, span) => {
            let mut hir_arms = Vec::new();
            for arm in arms {
                hir_arms.push(HirMatchArm {
                    pattern: arm.pattern.clone(),
                    body: lower_expr(&arm.body),
                    span: arm.span,
                });
            }
            HirExpr::Match(
                Box::new(lower_expr(val)),
                hir_arms,
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Call(callee, args, span) => {
            let mut hir_args = Vec::new();
            for arg in args {
                hir_args.push(lower_expr(arg));
            }
            HirExpr::Call(
                Box::new(lower_expr(callee)),
                hir_args,
                placeholder_type(*span),
                *span,
            )
        }
        Expr::MemberAccess(base, field, span) => {
            HirExpr::MemberAccess(
                Box::new(lower_expr(base)),
                field.clone(),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Index(base, idx, span) => {
            HirExpr::Index(
                Box::new(lower_expr(base)),
                Box::new(lower_expr(idx)),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Try(inner, span) => {
            HirExpr::Try(
                Box::new(lower_expr(inner)),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Await(inner, span) => {
            HirExpr::Await(
                Box::new(lower_expr(inner)),
                placeholder_type(*span),
                *span,
            )
        }
        Expr::Catch { expr: inner, error_var, fallback, span } => {
            HirExpr::Catch {
                expr: Box::new(lower_expr(inner)),
                error_var: error_var.clone(),
                fallback: Box::new(lower_expr(fallback)),
                ty: placeholder_type(*span),
                span: *span,
            }
        }
        Expr::Closure { params, body, span } => {
            let mut hir_params = Vec::new();
            for (name, is_mut) in params {
                hir_params.push((name.clone(), *is_mut, placeholder_type(*span)));
            }
            HirExpr::Closure {
                params: hir_params,
                body: Box::new(lower_expr(body)),
                ty: placeholder_type(*span),
                span: *span,
            }
        }
        Expr::StructInit { name, fields, span } => {
            let mut hir_fields = Vec::new();
            for (fname, fval) in fields {
                hir_fields.push((fname.clone(), lower_expr(fval)));
            }
            HirExpr::StructInit {
                name: name.clone(),
                fields: hir_fields,
                ty: placeholder_type(*span),
                span: *span,
            }
        }
        Expr::Mut(inner, span) => {
            HirExpr::Mut(
                Box::new(lower_expr(inner)),
                placeholder_type(*span),
                *span,
            )
        }

        // === DESUGARING INTENT-FIRST QUERY EXPRESSIONS ===

        // find [all] <var_name> in <collection> where <condition>
        // If single find: <collection>.filter(|var_name| <condition>).first()
        // If find all:    <collection>.filter(|var_name| <condition>)
        Expr::Find { all, var_name, collection, condition, span } => {
            let hir_coll = lower_expr(collection);

            // Closure: |var_name| condition
            let params = vec![(var_name.clone(), false, placeholder_type(*span))];
            let closure = HirExpr::Closure {
                params,
                body: Box::new(lower_expr(condition)),
                ty: placeholder_type(*span),
                span: *span,
            };

            // Call filter on collection
            let method_access = HirExpr::MemberAccess(
                Box::new(hir_coll),
                "filter".to_string(),
                placeholder_type(*span),
                *span,
            );

            let filter_call = HirExpr::Call(
                Box::new(method_access),
                vec![closure],
                placeholder_type(*span),
                *span,
            );

            if *all {
                filter_call
            } else {
                // Call first() on filtered collection
                let first_access = HirExpr::MemberAccess(
                    Box::new(filter_call),
                    "first".to_string(),
                    placeholder_type(*span),
                    *span,
                );

                HirExpr::Call(
                    Box::new(first_access),
                    vec![],
                    placeholder_type(*span),
                    *span,
                )
            }
        }
    }
}

// Helpers
fn lower_block_to_expr(stmts: &[Stmt], span: Span) -> HirExpr {
    let mut hir_stmts = Vec::new();
    for s in stmts {
        hir_stmts.push(lower_stmt(s));
    }
    HirExpr::Block(hir_stmts, None, placeholder_type(span), span)
}
