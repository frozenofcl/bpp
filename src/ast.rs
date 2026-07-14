use crate::token::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum PrimitiveType {
    Int,
    Uint,
    Float,
    Bool,
    Char,
    String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Primitive(PrimitiveType, Span),
    Custom(String, Span),
    Generic(String, Vec<Type>, Span),
    Array(Box<Type>, usize, Span),
    Slice(Box<Type>, Span),
    Tuple(Vec<Type>, Span),
    None(Span),
}

impl Type {
    pub fn span(&self) -> Span {
        match self {
            Type::Primitive(_, s) => *s,
            Type::Custom(_, s) => *s,
            Type::Generic(_, _, s) => *s,
            Type::Array(_, _, s) => *s,
            Type::Slice(_, s) => *s,
            Type::Tuple(_, s) => *s,
            Type::None(s) => *s,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Rem,
    Shl, Shr,
    Eq, Ne, Lt, Le, Gt, Ge,
    BitAnd, BitXor, BitOr,
    And, Or,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignOp {
    Assign,
    AddEq,
    SubEq,
    MulEq,
    DivEq,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    Wildcard(Span),
    Identifier(String, Span),
    Literal(LiteralPattern, Span),
    EnumVariant(String, Option<Vec<Pattern>>, Span),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LiteralPattern {
    Int(i64),
    Float(f64),
    String(String),
    Char(char),
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Identifier(String, Span),
    IntLiteral(i64, Span),
    FloatLiteral(f64, Span),
    StringLiteral(String, Span),
    CharLiteral(char, Span),
    BoolLiteral(bool, Span),
    NilLiteral(Span),

    Binary(BinaryOp, Box<Expr>, Box<Expr>, Span),
    Unary(UnaryOp, Box<Expr>, Span),
    Tuple(Vec<Expr>, Span),
    Array(Vec<Expr>, Span),
    
    Block(Vec<Stmt>, Option<Box<Expr>>, Span),
    If(Box<Expr>, Box<Expr>, Option<Box<Expr>>, Span),
    Match(Box<Expr>, Vec<MatchArm>, Span),
    Call(Box<Expr>, Vec<Expr>, Span),
    MemberAccess(Box<Expr>, String, Span),
    Index(Box<Expr>, Box<Expr>, Span),
    Try(Box<Expr>, Span), // expr?

    // Intent-First Search Expression
    // find [all] <var> in <collection> where <condition>
    Find {
        all: bool,
        var_name: String,
        collection: Box<Expr>,
        condition: Box<Expr>,
        span: Span,
    },
    
    // Struct instantiation
    StructInit {
        name: String,
        fields: Vec<(String, Expr)>,
        span: Span,
    },

    // Await concurrency operator
    Await(Box<Expr>, Span),

    // Catch error handling operator
    Catch {
        expr: Box<Expr>,
        error_var: Option<String>,
        fallback: Box<Expr>,
        span: Span,
    },

    // Closure expression E.g. |x| x + 1
    Closure {
        params: Vec<(String, bool)>, // parameter name, and mutability
        body: Box<Expr>,
        span: Span,
    },

    // Mut reference prefix (for inout call sites)
    Mut(Box<Expr>, Span),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Identifier(_, s) => *s,
            Expr::IntLiteral(_, s) => *s,
            Expr::FloatLiteral(_, s) => *s,
            Expr::StringLiteral(_, s) => *s,
            Expr::CharLiteral(_, s) => *s,
            Expr::BoolLiteral(_, s) => *s,
            Expr::NilLiteral(s) => *s,
            Expr::Binary(_, _, _, s) => *s,
            Expr::Unary(_, _, s) => *s,
            Expr::Tuple(_, s) => *s,
            Expr::Array(_, s) => *s,
            Expr::Block(_, _, s) => *s,
            Expr::If(_, _, _, s) => *s,
            Expr::Match(_, _, s) => *s,
            Expr::Call(_, _, s) => *s,
            Expr::MemberAccess(_, _, s) => *s,
            Expr::Index(_, _, s) => *s,
            Expr::Try(_, s) => *s,
            Expr::Find { span, .. } => *span,
            Expr::StructInit { span, .. } => *span,
            Expr::Await(_, span) => *span,
            Expr::Catch { span, .. } => *span,
            Expr::Closure { span, .. } => *span,
            Expr::Mut(_, span) => *span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Let {
        name: String,
        is_mut: bool,
        ty: Option<Type>,
        value: Option<Expr>,
        span: Span,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    Expr(Expr, Span),
    While {
        condition: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Loop {
        body: Vec<Stmt>,
        span: Span,
    },
    For {
        var_name: String,
        collection: Expr,
        body: Vec<Stmt>,
        span: Span,
    },
    Return(Option<Expr>, Span),
    Break(Span),
    Continue(Span),

    // Intent-First Statement
    // sort <collection> [by <field>] [asc | desc]
    Sort {
        collection: Expr,
        by_field: Option<String>,
        descending: bool,
        span: Span,
    },
    // remove <collection> where <condition>
    Remove {
        collection: Expr,
        var_name: String,
        condition: Expr,
        span: Span,
    },
    // update <collection> where <condition> set <assignments>
    Update {
        collection: Expr,
        var_name: String,
        condition: Expr,
        assignments: Vec<(String, Expr)>,
        span: Span,
    },
}

impl Stmt {
    pub fn span(&self) -> Span {
        match self {
            Stmt::Let { span, .. } => *span,
            Stmt::Assign { span, .. } => *span,
            Stmt::Expr(_, s) => *s,
            Stmt::While { span, .. } => *span,
            Stmt::Loop { span, .. } => *span,
            Stmt::For { span, .. } => *span,
            Stmt::Return(_, s) => *s,
            Stmt::Break(s) => *s,
            Stmt::Continue(s) => *s,
            Stmt::Sort { span, .. } => *span,
            Stmt::Remove { span, .. } => *span,
            Stmt::Update { span, .. } => *span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub is_mut: bool,
    pub is_inout: bool,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub name: String,
    pub is_mut: bool,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub name: String,
    pub payload: Option<Vec<Type>>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportType {
    All,
    List(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Fn {
        name: String,
        is_async: bool,
        is_export: bool,
        params: Vec<Param>,
        return_type: Option<Type>,
        body: Vec<Stmt>,
        span: Span,
    },
    Struct {
        name: String,
        is_export: bool,
        fields: Vec<StructField>,
        span: Span,
    },
    Enum {
        name: String,
        is_export: bool,
        variants: Vec<EnumVariant>,
        span: Span,
    },
    Actor {
        name: String,
        is_export: bool,
        fields: Vec<StructField>,
        methods: Vec<Item>, // Only Item::Fn is allowed here semantically
        span: Span,
    },
    Import {
        path: Vec<String>,
        imports: ImportType,
        alias: Option<String>,
        span: Span,
    },
}

impl Item {
    pub fn span(&self) -> Span {
        match self {
            Item::Fn { span, .. } => *span,
            Item::Struct { span, .. } => *span,
            Item::Enum { span, .. } => *span,
            Item::Actor { span, .. } => *span,
            Item::Import { span, .. } => *span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<Item>,
}
