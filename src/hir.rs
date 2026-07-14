use crate::token::Span;
use crate::ast::{Type, BinaryOp, UnaryOp, AssignOp, Pattern};

#[derive(Debug, Clone, PartialEq)]
pub struct HirProgram {
    pub items: Vec<HirItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HirItem {
    Import(Vec<String>, Option<String>, Span),
    Fn(HirFunction),
    Struct {
        name: String,
        is_export: bool,
        fields: Vec<HirStructField>,
        span: Span,
    },
    Enum {
        name: String,
        is_export: bool,
        variants: Vec<HirEnumVariant>,
        span: Span,
    },
    Actor {
        name: String,
        is_export: bool,
        fields: Vec<HirStructField>,
        methods: Vec<HirFunction>,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct HirFunction {
    pub name: String,
    pub is_export: bool,
    pub is_async: bool,
    pub params: Vec<HirParam>,
    pub return_type: Type,
    pub body: HirExpr, // Usually a HirExpr::Block
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HirParam {
    pub name: String,
    pub is_mut: bool,
    pub is_inout: bool,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HirStructField {
    pub name: String,
    pub is_mut: bool,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HirEnumVariant {
    pub name: String,
    pub types: Vec<Type>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HirMatchArm {
    pub pattern: Pattern, // We can reuse Pattern from AST
    pub body: HirExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HirStmt {
    Let {
        name: String,
        is_mut: bool,
        ty: Type,
        init: Option<HirExpr>,
        span: Span,
    },
    Assign {
        lhs: HirExpr,
        op: AssignOp,
        rhs: HirExpr,
        span: Span,
    },
    While {
        condition: HirExpr,
        body: HirExpr, // HirExpr::Block
        span: Span,
    },
    Loop {
        body: HirExpr, // HirExpr::Block
        span: Span,
    },
    For {
        var_name: String,
        collection: HirExpr,
        body: HirExpr, // HirExpr::Block
        span: Span,
    },
    Return(Option<HirExpr>, Span),
    Break(Span),
    Continue(Span),
    Expr(HirExpr, Span),
}

#[derive(Debug, Clone, PartialEq)]
pub enum HirExpr {
    Identifier(String, Type, Span),
    IntLiteral(i64, Type, Span),
    FloatLiteral(f64, Type, Span),
    StringLiteral(String, Type, Span),
    CharLiteral(char, Type, Span),
    BoolLiteral(bool, Type, Span),
    NilLiteral(Type, Span),
    Binary(BinaryOp, Box<HirExpr>, Box<HirExpr>, Type, Span),
    Unary(UnaryOp, Box<HirExpr>, Type, Span),
    Tuple(Vec<HirExpr>, Type, Span),
    Array(Vec<HirExpr>, Type, Span),
    Block(Vec<HirStmt>, Option<Box<HirExpr>>, Type, Span),
    If(Box<HirExpr>, Box<HirExpr>, Option<Box<HirExpr>>, Type, Span),
    Match(Box<HirExpr>, Vec<HirMatchArm>, Type, Span),
    Call(Box<HirExpr>, Vec<HirExpr>, Type, Span),
    MemberAccess(Box<HirExpr>, String, Type, Span),
    Index(Box<HirExpr>, Box<HirExpr>, Type, Span),
    Try(Box<HirExpr>, Type, Span),
    Await(Box<HirExpr>, Type, Span),
    Catch {
        expr: Box<HirExpr>,
        error_var: Option<String>,
        fallback: Box<HirExpr>,
        ty: Type,
        span: Span,
    },
    Closure {
        params: Vec<(String, bool, Type)>, // parameter name, mutability, type
        body: Box<HirExpr>,
        ty: Type,
        span: Span,
    },
    StructInit {
        name: String,
        fields: Vec<(String, HirExpr)>,
        ty: Type,
        span: Span,
    },
    Mut(Box<HirExpr>, Type, Span),
}

impl HirExpr {
    pub fn ty(&self) -> &Type {
        match self {
            HirExpr::Identifier(_, ty, _) => ty,
            HirExpr::IntLiteral(_, ty, _) => ty,
            HirExpr::FloatLiteral(_, ty, _) => ty,
            HirExpr::StringLiteral(_, ty, _) => ty,
            HirExpr::CharLiteral(_, ty, _) => ty,
            HirExpr::BoolLiteral(_, ty, _) => ty,
            HirExpr::NilLiteral(ty, _) => ty,
            HirExpr::Binary(_, _, _, ty, _) => ty,
            HirExpr::Unary(_, _, ty, _) => ty,
            HirExpr::Tuple(_, ty, _) => ty,
            HirExpr::Array(_, ty, _) => ty,
            HirExpr::Block(_, _, ty, _) => ty,
            HirExpr::If(_, _, _, ty, _) => ty,
            HirExpr::Match(_, _, ty, _) => ty,
            HirExpr::Call(_, _, ty, _) => ty,
            HirExpr::MemberAccess(_, _, ty, _) => ty,
            HirExpr::Index(_, _, ty, _) => ty,
            HirExpr::Try(_, ty, _) => ty,
            HirExpr::Await(_, ty, _) => ty,
            HirExpr::Catch { ty, .. } => ty,
            HirExpr::Closure { ty, .. } => ty,
            HirExpr::StructInit { ty, .. } => ty,
            HirExpr::Mut(_, ty, _) => ty,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            HirExpr::Identifier(_, _, span) => *span,
            HirExpr::IntLiteral(_, _, span) => *span,
            HirExpr::FloatLiteral(_, _, span) => *span,
            HirExpr::StringLiteral(_, _, span) => *span,
            HirExpr::CharLiteral(_, _, span) => *span,
            HirExpr::BoolLiteral(_, _, span) => *span,
            HirExpr::NilLiteral(_, span) => *span,
            HirExpr::Binary(_, _, _, _, span) => *span,
            HirExpr::Unary(_, _, _, span) => *span,
            HirExpr::Tuple(_, _, span) => *span,
            HirExpr::Array(_, _, span) => *span,
            HirExpr::Block(_, _, _, span) => *span,
            HirExpr::If(_, _, _, _, span) => *span,
            HirExpr::Match(_, _, _, span) => *span,
            HirExpr::Call(_, _, _, span) => *span,
            HirExpr::MemberAccess(_, _, _, span) => *span,
            HirExpr::Index(_, _, _, span) => *span,
            HirExpr::Try(_, _, span) => *span,
            HirExpr::Await(_, _, span) => *span,
            HirExpr::Catch { span, .. } => *span,
            HirExpr::Closure { span, .. } => *span,
            HirExpr::StructInit { span, .. } => *span,
            HirExpr::Mut(_, _, span) => *span,
        }
    }
}
