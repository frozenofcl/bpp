use std::collections::HashMap;
use crate::hir::{HirProgram, HirItem, HirStmt, HirExpr, HirFunction, HirParam};
use crate::mir::{MirProgram, MirBody, BasicBlock, MirStatement, MirTerminator, MirVar, MirOperand, MirRvalue, ConstValue};
use crate::ast::{Type, PrimitiveType, BinaryOp, UnaryOp, AssignOp};

pub struct MirLowerer {
    body: MirBody,
    var_map: HashMap<String, MirVar>,
    temp_counter: usize,
    current_block: usize,
}

impl MirLowerer {
    pub fn new() -> Self {
        let mut body = MirBody::new(0);
        // Initialize entry basic block bb0
        body.basic_blocks.push(BasicBlock {
            statements: Vec::new(),
            terminator: None,
        });

        Self {
            body,
            var_map: HashMap::new(),
            temp_counter: 0,
            current_block: 0,
        }
    }

    fn new_temp(&mut self, ty: Type) -> MirVar {
        self.temp_counter += 1;
        let temp = MirVar::Temporary(self.temp_counter);
        self.body.locals.insert(temp.clone(), ty);
        temp
    }

    fn new_block(&mut self) -> usize {
        self.body.basic_blocks.push(BasicBlock {
            statements: Vec::new(),
            terminator: None,
        });
        self.body.basic_blocks.len() - 1
    }

    fn push_statement(&mut self, stmt: MirStatement) {
        self.body.basic_blocks[self.current_block].statements.push(stmt);
    }

    fn set_terminator(&mut self, term: MirTerminator) {
        if self.body.basic_blocks[self.current_block].terminator.is_none() {
            self.body.basic_blocks[self.current_block].terminator = Some(term);
        }
    }

    pub fn lower_program(program: &HirProgram) -> Result<MirProgram, String> {
        let mut mir_prog = MirProgram::new();

        for item in &program.items {
            match item {
                HirItem::Fn(func) => {
                    let mut lowerer = MirLowerer::new();
                    lowerer.body.arg_count = func.params.len();
                    
                    // Set up return value local _0
                    lowerer.body.locals.insert(MirVar::ReturnVal, func.return_type.clone());

                    // Map function arguments
                    for param in &func.params {
                        let arg_var = MirVar::Local(param.name.clone());
                        lowerer.body.locals.insert(arg_var.clone(), param.ty.clone());
                        lowerer.var_map.insert(param.name.clone(), arg_var.clone());
                        lowerer.push_statement(MirStatement::StorageLive(arg_var));
                    }

                    // Lower the function body expression
                    let res_op = lowerer.lower_expr(&func.body)?;
                    
                    // Assign body result toReturnValue if it's not already terminated
                    lowerer.push_statement(MirStatement::Assign(MirVar::ReturnVal, MirRvalue::Use(res_op)));
                    lowerer.set_terminator(MirTerminator::Return);

                    mir_prog.functions.insert(func.name.clone(), lowerer.body);
                }
                HirItem::Actor { name, methods, .. } => {
                    for method in methods {
                        let mut lowerer = MirLowerer::new();
                        lowerer.body.arg_count = method.params.len();

                        // Set up return value local _0
                        lowerer.body.locals.insert(MirVar::ReturnVal, method.return_type.clone());

                        // Map function arguments
                        for param in &method.params {
                            let arg_var = MirVar::Local(param.name.clone());
                            lowerer.body.locals.insert(arg_var.clone(), param.ty.clone());
                            lowerer.var_map.insert(param.name.clone(), arg_var.clone());
                            lowerer.push_statement(MirStatement::StorageLive(arg_var));
                        }

                        // Lower method body
                        let res_op = lowerer.lower_expr(&method.body)?;
                        lowerer.push_statement(MirStatement::Assign(MirVar::ReturnVal, MirRvalue::Use(res_op)));
                        lowerer.set_terminator(MirTerminator::Return);

                        let method_key = format!("{}::{}", name, method.name);
                        mir_prog.functions.insert(method_key, lowerer.body);
                    }
                }
                _ => {}
            }
        }

        Ok(mir_prog)
    }

    fn lower_stmt(&mut self, stmt: &HirStmt) -> Result<(), String> {
        match stmt {
            HirStmt::Let { name, ty, init, .. } => {
                let var = MirVar::Local(name.clone());
                self.body.locals.insert(var.clone(), ty.clone());
                self.var_map.insert(name.clone(), var.clone());
                self.push_statement(MirStatement::StorageLive(var.clone()));
                
                if let Some(expr) = init {
                    let op = self.lower_expr(expr)?;
                    self.push_statement(MirStatement::Assign(var, MirRvalue::Use(op)));
                }
            }
            HirStmt::Assign { lhs, op, rhs, .. } => {
                let rhs_op = self.lower_expr(rhs)?;
                let lhs_expr: &HirExpr = lhs;
                if let HirExpr::Identifier(name, _, _) = lhs_expr {
                    if let Some(var) = self.var_map.get(name.as_str()).cloned() {
                        match op {
                            AssignOp::Assign => {
                                self.push_statement(MirStatement::Assign(var, MirRvalue::Use(rhs_op)));
                            }
                            AssignOp::AddEq => {
                                let lhs_op = MirOperand::Copy(var.clone());
                                let rval = MirRvalue::BinaryOp(BinaryOp::Add, lhs_op, rhs_op);
                                self.push_statement(MirStatement::Assign(var, rval));
                            }
                            AssignOp::SubEq => {
                                let lhs_op = MirOperand::Copy(var.clone());
                                let rval = MirRvalue::BinaryOp(BinaryOp::Sub, lhs_op, rhs_op);
                                self.push_statement(MirStatement::Assign(var, rval));
                            }
                            AssignOp::MulEq => {
                                let lhs_op = MirOperand::Copy(var.clone());
                                let rval = MirRvalue::BinaryOp(BinaryOp::Mul, lhs_op, rhs_op);
                                self.push_statement(MirStatement::Assign(var, rval));
                            }
                            AssignOp::DivEq => {
                                let lhs_op = MirOperand::Copy(var.clone());
                                let rval = MirRvalue::BinaryOp(BinaryOp::Div, lhs_op, rhs_op);
                                self.push_statement(MirStatement::Assign(var, rval));
                            }
                        }
                    }
                }
            }
            HirStmt::Expr(expr, _) => {
                self.lower_expr(expr)?;
            }
            HirStmt::While { condition, body, .. } => {
                let cond_bb = self.new_block();
                let body_bb = self.new_block();
                let exit_bb = self.new_block();

                self.set_terminator(MirTerminator::Goto(cond_bb));

                // Lower condition block
                self.current_block = cond_bb;
                let cond_op = self.lower_expr(condition)?;
                self.set_terminator(MirTerminator::SwitchInt {
                    discriminant: cond_op,
                    targets: vec![(1, body_bb)],
                    otherwise: exit_bb,
                });

                // Lower body block
                self.current_block = body_bb;
                self.lower_expr(body)?;
                self.set_terminator(MirTerminator::Goto(cond_bb));

                // Switch to exit block
                self.current_block = exit_bb;
            }
            HirStmt::Loop { body, .. } => {
                let loop_start_bb = self.new_block();
                let loop_body_bb = self.new_block();
                self.set_terminator(MirTerminator::Goto(loop_start_bb));

                self.current_block = loop_start_bb;
                self.set_terminator(MirTerminator::Goto(loop_body_bb));

                self.current_block = loop_body_bb;
                self.lower_expr(body)?;
                self.set_terminator(MirTerminator::Goto(loop_start_bb));
            }
            HirStmt::For { var_name, collection, body, span } => {
                let cond_bb = self.new_block();
                let body_bb = self.new_block();
                let exit_bb = self.new_block();

                self.set_terminator(MirTerminator::Goto(cond_bb));

                self.current_block = cond_bb;
                let iter_op = self.lower_expr(collection)?;
                self.set_terminator(MirTerminator::SwitchInt {
                    discriminant: iter_op,
                    targets: vec![(1, body_bb)],
                    otherwise: exit_bb,
                });

                self.current_block = body_bb;
                let loop_var = MirVar::Local(var_name.clone());
                self.body.locals.insert(loop_var.clone(), Type::None(*span));
                self.var_map.insert(var_name.clone(), loop_var.clone());
                self.push_statement(MirStatement::StorageLive(loop_var));

                self.lower_expr(body)?;
                self.set_terminator(MirTerminator::Goto(cond_bb));

                self.current_block = exit_bb;
            }
            HirStmt::Return(val, span) => {
                let ret_op = if let Some(expr) = val {
                    self.lower_expr(expr)?
                } else {
                    MirOperand::Constant(ConstValue::Nil, Type::None(*span))
                };
                self.push_statement(MirStatement::Assign(MirVar::ReturnVal, MirRvalue::Use(ret_op)));
                self.set_terminator(MirTerminator::Return);
            }
            HirStmt::Break(_) => {
                // Simplified control flow: jump back or placeholder Goto
            }
            HirStmt::Continue(_) => {}
        }
        Ok(())
    }

    fn lower_expr(&mut self, expr: &HirExpr) -> Result<MirOperand, String> {
        match expr {
            HirExpr::IntLiteral(v, _, span) => {
                Ok(MirOperand::Constant(ConstValue::Int(*v), Type::Primitive(PrimitiveType::Int, *span)))
            }
            HirExpr::FloatLiteral(v, _, span) => {
                Ok(MirOperand::Constant(ConstValue::Float(*v), Type::Primitive(PrimitiveType::Float, *span)))
            }
            HirExpr::StringLiteral(v, _, span) => {
                Ok(MirOperand::Constant(ConstValue::String(v.clone()), Type::Primitive(PrimitiveType::String, *span)))
            }
            HirExpr::CharLiteral(v, _, span) => {
                Ok(MirOperand::Constant(ConstValue::Char(*v), Type::Primitive(PrimitiveType::Char, *span)))
            }
            HirExpr::BoolLiteral(v, _, span) => {
                Ok(MirOperand::Constant(ConstValue::Bool(*v), Type::Primitive(PrimitiveType::Bool, *span)))
            }
            HirExpr::NilLiteral(_, span) => {
                Ok(MirOperand::Constant(ConstValue::Nil, Type::None(*span)))
            }
            HirExpr::Identifier(name, ty, span) => {
                if let Some(var) = self.var_map.get(name) {
                    Ok(MirOperand::Copy(var.clone()))
                } else {
                    // Constant mapping for globals
                    Ok(MirOperand::Constant(ConstValue::String(name.clone()), ty.clone()))
                }
            }
            HirExpr::Binary(op, lhs, rhs, ty, span) => {
                let l_op = self.lower_expr(lhs)?;
                let r_op = self.lower_expr(rhs)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::BinaryOp(op.clone(), l_op, r_op)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Unary(op, inner, ty, span) => {
                let inner_op = self.lower_expr(inner)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::UnaryOp(op.clone(), inner_op)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Tuple(exprs, ty, span) => {
                let mut ops = Vec::new();
                for e in exprs {
                    ops.push(self.lower_expr(e)?);
                }
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Tuple(ops)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Array(exprs, ty, span) => {
                let mut ops = Vec::new();
                for e in exprs {
                    ops.push(self.lower_expr(e)?);
                }
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Array(ops)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::StructInit { name, fields, ty, span } => {
                let mut f_ops = Vec::new();
                for (f_name, f_expr) in fields {
                    f_ops.push((f_name.clone(), self.lower_expr(f_expr)?));
                }
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Struct(name.clone(), f_ops)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Block(stmts, yield_expr, _, span) => {
                for stmt in stmts {
                    self.lower_stmt(stmt)?;
                }
                if let Some(expr) = yield_expr {
                    self.lower_expr(expr)
                } else {
                    Ok(MirOperand::Constant(ConstValue::Nil, Type::None(*span)))
                }
            }
            HirExpr::If(cond, then_br, else_br, ty, span) => {
                let cond_op = self.lower_expr(cond)?;
                let then_bb = self.new_block();
                let else_bb = self.new_block();
                let join_bb = self.new_block();

                self.set_terminator(MirTerminator::SwitchInt {
                    discriminant: cond_op,
                    targets: vec![(1, then_bb)],
                    otherwise: else_bb,
                });

                let temp = self.new_temp(ty.clone());

                // Lower then branch
                self.current_block = then_bb;
                let then_op = self.lower_expr(then_br)?;
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(then_op)));
                self.set_terminator(MirTerminator::Goto(join_bb));

                // Lower else branch
                self.current_block = else_bb;
                if let Some(eb) = else_br {
                    let else_op = self.lower_expr(eb)?;
                    self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(else_op)));
                } else {
                    self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(MirOperand::Constant(ConstValue::Nil, Type::None(*span)))));
                }
                self.set_terminator(MirTerminator::Goto(join_bb));

                // Move to join block
                self.current_block = join_bb;
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Call(callee, args, ty, span) => {
                let callee_op = self.lower_expr(callee)?;
                let mut arg_ops = Vec::new();
                for arg in args {
                    arg_ops.push(self.lower_expr(arg)?);
                }
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Call(callee_op, arg_ops)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::MemberAccess(base, field, ty, span) => {
                let base_op = self.lower_expr(base)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::MemberAccess(base_op, field.clone())));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Index(base, index, ty, span) => {
                let base_op = self.lower_expr(base)?;
                let index_op = self.lower_expr(index)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::BinaryOp(BinaryOp::Add, base_op, index_op))); // Simplification
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Try(inner, ty, span) => {
                let inner_op = self.lower_expr(inner)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(inner_op)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Await(inner, ty, span) => {
                let inner_op = self.lower_expr(inner)?;
                let temp = self.new_temp(ty.clone());
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(inner_op)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Catch { expr, error_var, fallback, ty, span } => {
                let expr_op = self.lower_expr(expr)?;
                let fallback_bb = self.new_block();
                let join_bb = self.new_block();

                // Switch branching based on error placeholder check
                self.set_terminator(MirTerminator::SwitchInt {
                    discriminant: expr_op.clone(),
                    targets: vec![],
                    otherwise: fallback_bb,
                });

                let temp = self.new_temp(ty.clone());

                // Lower fallback block
                self.current_block = fallback_bb;
                if let Some(err_name) = error_var {
                    let err_var = MirVar::Local(err_name.clone());
                    self.body.locals.insert(err_var.clone(), Type::Primitive(PrimitiveType::String, *span));
                    self.var_map.insert(err_name.clone(), err_var.clone());
                    self.push_statement(MirStatement::StorageLive(err_var.clone()));
                    self.push_statement(MirStatement::Assign(err_var, MirRvalue::Use(MirOperand::Constant(ConstValue::String("Error".to_string()), Type::Primitive(PrimitiveType::String, *span)))));
                }
                let fallback_op = self.lower_expr(fallback)?;
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(fallback_op)));
                self.set_terminator(MirTerminator::Goto(join_bb));

                self.current_block = join_bb;
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Match(val, arms, ty, span) => {
                let val_op = self.lower_expr(val)?;
                let temp = self.new_temp(ty.clone());
                let join_bb = self.new_block();

                for arm in arms {
                    let arm_bb = self.new_block();
                    // Lower match branch
                    self.current_block = arm_bb;
                    let arm_op = self.lower_expr(&arm.body)?;
                    self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(arm_op)));
                    self.set_terminator(MirTerminator::Goto(join_bb));
                }

                self.current_block = join_bb;
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Closure { body, ty, .. } => {
                let temp = self.new_temp(ty.clone());
                let body_op = self.lower_expr(body)?;
                self.push_statement(MirStatement::Assign(temp.clone(), MirRvalue::Use(body_op)));
                Ok(MirOperand::Move(temp))
            }
            HirExpr::Mut(inner, _, _) => {
                self.lower_expr(inner)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Parser;
    use crate::lowering::lower_program;

    #[test]
    fn test_mir_lowering_basic() {
        let source = "
            fn foo() -> int {
                let x = 10
                let y = x + 20
                return y
            }
        ";
        let mut parser = Parser::new(source);
        let ast_program = parser.parse_program().unwrap();
        let hir_program = lower_program(&ast_program);
        let mir_program = MirLowerer::lower_program(&hir_program).unwrap();

        assert!(mir_program.functions.contains_key("foo"));
        let body = &mir_program.functions["foo"];
        assert!(!body.basic_blocks.is_empty());
    }
}
