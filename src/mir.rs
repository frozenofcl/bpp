use std::collections::HashMap;
use crate::ast::{Type, BinaryOp, UnaryOp};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MirVar {
    Temporary(usize), // _1, _2, etc.
    Local(String),    // user variable
    ReturnVal,        // _0 representing the return value
}

impl std::fmt::Display for MirVar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MirVar::Temporary(id) => write!(f, "_{}", id),
            MirVar::Local(name) => write!(f, "{}", name),
            MirVar::ReturnVal => write!(f, "_0"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConstValue {
    Int(i64),
    Float(f64),
    String(String),
    Char(char),
    Bool(bool),
    Nil,
}

impl std::fmt::Display for ConstValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConstValue::Int(v) => write!(f, "{}", v),
            ConstValue::Float(v) => write!(f, "{:.1}", v),
            ConstValue::String(v) => write!(f, "{:?}", v),
            ConstValue::Char(v) => write!(f, "'{}'", v),
            ConstValue::Bool(v) => write!(f, "{}", v),
            ConstValue::Nil => write!(f, "nil"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MirOperand {
    Copy(MirVar),
    Move(MirVar),
    Constant(ConstValue, Type),
}

impl std::fmt::Display for MirOperand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MirOperand::Copy(v) => write!(f, "copy {}", v),
            MirOperand::Move(v) => write!(f, "move {}", v),
            MirOperand::Constant(c, _) => write!(f, "const {}", c),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MirRvalue {
    Use(MirOperand),
    BinaryOp(BinaryOp, MirOperand, MirOperand),
    UnaryOp(UnaryOp, MirOperand),
    Tuple(Vec<MirOperand>),
    Array(Vec<MirOperand>),
    Struct(String, Vec<(String, MirOperand)>),
    Call(MirOperand, Vec<MirOperand>),
    MemberAccess(MirOperand, String),
}

impl std::fmt::Display for MirRvalue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MirRvalue::Use(op) => write!(f, "{}", op),
            MirRvalue::BinaryOp(op, l, r) => write!(f, "BinaryOp({:?}, {}, {})", op, l, r),
            MirRvalue::UnaryOp(op, inner) => write!(f, "UnaryOp({:?}, {})", op, inner),
            MirRvalue::Tuple(ops) => {
                let ops_str: Vec<String> = ops.iter().map(|o| o.to_string()).collect();
                write!(f, "({})", ops_str.join(", "))
            }
            MirRvalue::Array(ops) => {
                let ops_str: Vec<String> = ops.iter().map(|o| o.to_string()).collect();
                write!(f, "[{}]", ops_str.join(", "))
            }
            MirRvalue::Struct(name, fields) => {
                let fields_str: Vec<String> = fields.iter().map(|(n, o)| format!("{}: {}", n, o)).collect();
                write!(f, "{} {{ {} }}", name, fields_str.join(", "))
            }
            MirRvalue::Call(callee, args) => {
                let args_str: Vec<String> = args.iter().map(|o| o.to_string()).collect();
                write!(f, "{}({})", callee, args_str.join(", "))
            }
            MirRvalue::MemberAccess(base, field) => {
                write!(f, "{}.{}", base, field)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MirStatement {
    Assign(MirVar, MirRvalue),
    StorageLive(MirVar),
    StorageDead(MirVar),
    Nop,
}

impl std::fmt::Display for MirStatement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MirStatement::Assign(v, rv) => write!(f, "{} = {};", v, rv),
            MirStatement::StorageLive(v) => write!(f, "StorageLive({});", v),
            MirStatement::StorageDead(v) => write!(f, "StorageDead({});", v),
            MirStatement::Nop => write!(f, "nop;"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MirTerminator {
    Goto(usize),
    SwitchInt {
        discriminant: MirOperand,
        targets: Vec<(u64, usize)>,
        otherwise: usize,
    },
    Return,
    Unreachable,
}

impl std::fmt::Display for MirTerminator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MirTerminator::Goto(bb) => write!(f, "goto bb{};", bb),
            MirTerminator::SwitchInt { discriminant, targets, otherwise } => {
                let targets_str: Vec<String> = targets.iter().map(|(val, bb)| format!("{}: bb{}", val, bb)).collect();
                write!(f, "switch {} -> [{}, otherwise: bb{}];", discriminant, targets_str.join(", "), otherwise)
            }
            MirTerminator::Return => write!(f, "return;"),
            MirTerminator::Unreachable => write!(f, "unreachable;"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicBlock {
    pub statements: Vec<MirStatement>,
    pub terminator: Option<MirTerminator>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MirBody {
    pub basic_blocks: Vec<BasicBlock>,
    pub locals: HashMap<MirVar, Type>,
    pub arg_count: usize,
}

impl MirBody {
    pub fn new(arg_count: usize) -> Self {
        Self {
            basic_blocks: Vec::new(),
            locals: HashMap::new(),
            arg_count,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MirProgram {
    pub functions: HashMap<String, MirBody>,
}

impl MirProgram {
    pub fn new() -> Self {
        Self {
            functions: HashMap::new(),
        }
    }
}
