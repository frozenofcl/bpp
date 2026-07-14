/// Represents a range of source code.
/// Offsets are 0-indexed byte indices in the source string.
/// `line` and `column` are 1-indexed for human readability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self { start, end, line, column }
    }

    /// Combines two spans, creating a span that covers both.
    pub fn merge(self, other: Span) -> Self {
        let start = std::cmp::min(self.start, other.start);
        let end = std::cmp::max(self.end, other.end);
        let (line, column) = if self.start <= other.start {
            (self.line, self.column)
        } else {
            (other.line, other.column)
        };
        Self { start, end, line, column }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals & Identifiers
    Identifier(String),
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    BoolLiteral(bool),

    // Keywords - Declarations
    Let,
    Mut,
    Fn,
    Struct,
    Enum,
    Interface,
    Impl,
    Actor,
    Import,
    Export,
    As,

    // Keywords - Control Flow
    If,
    Else,
    Match,
    While,
    Loop,
    For,
    In,
    Return,
    Break,
    Continue,

    // Keywords - Error Handling
    Try,
    Catch,

    // Keywords - Intent-First
    Sort,
    Find,
    Remove,
    Update,
    Where,
    Set,
    By,
    Asc,
    Desc,
    All,

    // Keywords - Concurrency & Constants
    Async,
    Await,
    Nil,
    Inout,
    FatArrow,

    // Operators & Punctuation
    Assign,      // =
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    
    PlusEq,      // +=
    MinusEq,     // -=
    StarEq,      // *=
    SlashEq,     // /=

    Shl,         // <<
    Shr,         // >>

    EqEq,        // ==
    NotEq,       // !=
    Lt,          // <
    LtEq,        // <=
    Gt,          // >
    GtEq,        // >=

    Amp,         // &
    Hat,         // ^
    Pipe,        // |
    AmpAmp,      // &&
    PipePipe,    // ||
    Not,         // !

    Dot,         // .
    Question,    // ?
    Colon,       // :
    DoubleColon, // ::
    Comma,       // ,
    Arrow,       // ->

    OpenParen,    // (
    CloseParen,   // )
    OpenBrace,    // {
    CloseBrace,   // }
    OpenBracket,  // [
    CloseBracket, // ]

    // Special
    Eof,
    Invalid(String),
}

impl TokenKind {
    pub fn to_string(&self) -> String {
        match self {
            TokenKind::Identifier(s) => s.clone(),
            TokenKind::IntLiteral(n) => n.to_string(),
            TokenKind::FloatLiteral(f) => f.to_string(),
            TokenKind::StringLiteral(s) => format!("\"{}\"", s),
            TokenKind::CharLiteral(c) => format!("'{}'", c),
            TokenKind::BoolLiteral(b) => b.to_string(),

            TokenKind::Let => "let".to_string(),
            TokenKind::Mut => "mut".to_string(),
            TokenKind::Fn => "fn".to_string(),
            TokenKind::Struct => "struct".to_string(),
            TokenKind::Enum => "enum".to_string(),
            TokenKind::Interface => "interface".to_string(),
            TokenKind::Impl => "impl".to_string(),
            TokenKind::Actor => "actor".to_string(),
            TokenKind::Import => "import".to_string(),
            TokenKind::Export => "export".to_string(),
            TokenKind::As => "as".to_string(),

            TokenKind::If => "if".to_string(),
            TokenKind::Else => "else".to_string(),
            TokenKind::Match => "match".to_string(),
            TokenKind::While => "while".to_string(),
            TokenKind::Loop => "loop".to_string(),
            TokenKind::For => "for".to_string(),
            TokenKind::In => "in".to_string(),
            TokenKind::Return => "return".to_string(),
            TokenKind::Break => "break".to_string(),
            TokenKind::Continue => "continue".to_string(),

            TokenKind::Try => "try".to_string(),
            TokenKind::Catch => "catch".to_string(),

            TokenKind::Sort => "sort".to_string(),
            TokenKind::Find => "find".to_string(),
            TokenKind::Remove => "remove".to_string(),
            TokenKind::Update => "update".to_string(),
            TokenKind::Where => "where".to_string(),
            TokenKind::Set => "set".to_string(),
            TokenKind::By => "by".to_string(),
            TokenKind::Asc => "asc".to_string(),
            TokenKind::Desc => "desc".to_string(),
            TokenKind::All => "all".to_string(),

            TokenKind::Async => "async".to_string(),
            TokenKind::Await => "await".to_string(),
            TokenKind::Nil => "nil".to_string(),
            TokenKind::Inout => "inout".to_string(),

            TokenKind::Assign => "=".to_string(),
            TokenKind::Plus => "+".to_string(),
            TokenKind::Minus => "-".to_string(),
            TokenKind::Star => "*".to_string(),
            TokenKind::Slash => "/".to_string(),
            TokenKind::Percent => "%".to_string(),
            
            TokenKind::PlusEq => "+=".to_string(),
            TokenKind::MinusEq => "-=".to_string(),
            TokenKind::StarEq => "*=".to_string(),
            TokenKind::SlashEq => "/=".to_string(),

            TokenKind::Shl => "<<".to_string(),
            TokenKind::Shr => ">>".to_string(),

            TokenKind::EqEq => "==".to_string(),
            TokenKind::NotEq => "!=".to_string(),
            TokenKind::Lt => "<".to_string(),
            TokenKind::LtEq => "<=".to_string(),
            TokenKind::Gt => ">".to_string(),
            TokenKind::GtEq => ">=".to_string(),

            TokenKind::Amp => "&".to_string(),
            TokenKind::Hat => "^".to_string(),
            TokenKind::Pipe => "|".to_string(),
            TokenKind::AmpAmp => "&&".to_string(),
            TokenKind::PipePipe => "||".to_string(),
            TokenKind::Not => "!".to_string(),

            TokenKind::Dot => ".".to_string(),
            TokenKind::Question => "?".to_string(),
            TokenKind::Colon => ":".to_string(),
            TokenKind::DoubleColon => "::".to_string(),
            TokenKind::Comma => ",".to_string(),
            TokenKind::Arrow => "->".to_string(),
            TokenKind::FatArrow => "=>".to_string(),

            TokenKind::OpenParen => "(".to_string(),
            TokenKind::CloseParen => ")".to_string(),
            TokenKind::OpenBrace => "{".to_string(),
            TokenKind::CloseBrace => "}".to_string(),
            TokenKind::OpenBracket => "[".to_string(),
            TokenKind::CloseBracket => "]".to_string(),

            TokenKind::Eof => "<EOF>".to_string(),
            TokenKind::Invalid(s) => format!("invalid token: {}", s),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}
