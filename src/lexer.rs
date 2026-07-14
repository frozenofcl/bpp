use crate::token::{Token, TokenKind, Span};
use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Clone)]
pub struct Lexer<'a> {
    source: &'a str,
    chars: Peekable<CharIndices<'a>>,
    byte_index: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            chars: source.char_indices().peekable(),
            byte_index: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    fn advance(&mut self) -> Option<char> {
        if let Some((idx, c)) = self.chars.next() {
            self.byte_index = idx + c.len_utf8();
            if c == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            Some(c)
        } else {
            self.byte_index = self.source.len();
            None
        }
    }

    fn current_span(&self, start_idx: usize, start_line: usize, start_col: usize) -> Span {
        Span::new(start_idx, self.byte_index, start_line, start_col)
    }

    fn skip_whitespace_and_comments(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == '/' {
                // Peek ahead to see if it's a comment
                let mut temp = self.chars.clone();
                temp.next(); // Skip '/'
                if let Some((_, '/')) = temp.next() {
                    // Check if it's a doc comment '///'
                    if let Some((_, '/')) = temp.next() {
                        // Doc comment, do not skip immediately if we want to parse doc comments,
                        // but for simplicity in lexing, we treat all comments as skipped or returned.
                        // Let's skip it here.
                    }
                    // Skip to end of line
                    self.advance(); // consume '/'
                    self.advance(); // consume '/'
                    while let Some(cc) = self.peek() {
                        if cc == '\n' {
                            break;
                        }
                        self.advance();
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    fn read_identifier(&mut self, first_char: char) -> TokenKind {
        let mut text = String::new();
        text.push(first_char);

        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' {
                text.push(c);
                self.advance();
            } else {
                break;
            }
        }

        match text.as_str() {
            // Declarations
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "fn" => TokenKind::Fn,
            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "interface" => TokenKind::Interface,
            "impl" => TokenKind::Impl,
            "actor" => TokenKind::Actor,
            "import" => TokenKind::Import,
            "export" => TokenKind::Export,
            "as" => TokenKind::As,

            // Control flow
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "match" => TokenKind::Match,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "return" => TokenKind::Return,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,

            // Error handling
            "try" => TokenKind::Try,
            "catch" => TokenKind::Catch,

            // Intent-First
            "sort" => TokenKind::Sort,
            "find" => TokenKind::Find,
            "remove" => TokenKind::Remove,
            "update" => TokenKind::Update,
            "where" => TokenKind::Where,
            "set" => TokenKind::Set,
            "by" => TokenKind::By,
            "asc" => TokenKind::Asc,
            "desc" => TokenKind::Desc,
            "all" => TokenKind::All,

            // Concurrency & Constants
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,
            "nil" => TokenKind::Nil,
            "inout" => TokenKind::Inout,
            "true" => TokenKind::BoolLiteral(true),
            "false" => TokenKind::BoolLiteral(false),

            _ => TokenKind::Identifier(text),
        }
    }

    fn read_number(&mut self, first_char: char) -> TokenKind {
        let mut text = String::new();
        text.push(first_char);

        // Check for hexadecimal, binary, octal literals
        if first_char == '0' {
            if let Some(next) = self.peek() {
                if next == 'x' || next == 'b' || next == 'o' {
                    text.push(next);
                    self.advance(); // consume radix marker
                    
                    while let Some(c) = self.peek() {
                        if c.is_ascii_hexdigit() || c == '_' {
                            if c != '_' {
                                text.push(c);
                            }
                            self.advance();
                        } else {
                            break;
                        }
                    }

                    let radix = match next {
                        'x' => 16,
                        'b' => 2,
                        'o' => 8,
                        _ => unreachable!(),
                    };

                    let val = i64::from_str_radix(&text[2..], radix);
                    return match val {
                        Ok(n) => TokenKind::IntLiteral(n),
                        Err(_) => TokenKind::Invalid(format!("invalid base-{} integer literal: {}", radix, text)),
                    };
                }
            }
        }

        let mut is_float = false;

        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '_' {
                if c != '_' {
                    text.push(c);
                }
                self.advance();
            } else if c == '.' {
                // Ensure dot is followed by a digit or is part of a float (not range e.g. 0..2)
                let mut temp = self.chars.clone();
                temp.next(); // Skip '.'
                if let Some((_, next_char)) = temp.next() {
                    if next_char.is_ascii_digit() {
                        is_float = true;
                        text.push(c);
                        self.advance(); // consume '.'
                    } else {
                        break; // likely range operator or method call
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Handle exponent notation e.g. 1e-10
        if let Some('e') | Some('E') = self.peek() {
            is_float = true;
            text.push(self.advance().unwrap()); // consume 'e'/'E'
            if let Some('+') | Some('-') = self.peek() {
                text.push(self.advance().unwrap());
            }
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() {
                    text.push(c);
                    self.advance();
                } else {
                    break;
                }
            }
        }

        if is_float {
            match text.parse::<f64>() {
                Ok(f) => TokenKind::FloatLiteral(f),
                Err(_) => TokenKind::Invalid(format!("invalid float literal: {}", text)),
            }
        } else {
            match text.parse::<i64>() {
                Ok(n) => TokenKind::IntLiteral(n),
                Err(_) => TokenKind::Invalid(format!("invalid integer literal: {}", text)),
            }
        }
    }

    fn read_string_literal(&mut self) -> TokenKind {
        let mut text = String::new();
        // The double quote `"` is already consumed.

        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance(); // consume ending `"`
                return TokenKind::StringLiteral(text);
            } else if c == '\\' {
                self.advance(); // consume `\`
                if let Some(esc) = self.advance() {
                    match esc {
                        'n' => text.push('\n'),
                        'r' => text.push('\r'),
                        't' => text.push('\t'),
                        '\\' => text.push('\\'),
                        '"' => text.push('"'),
                        '0' => text.push('\0'),
                        _ => text.push(esc),
                    }
                } else {
                    return TokenKind::Invalid("unterminated escape sequence in string literal".to_string());
                }
            } else {
                text.push(c);
                self.advance();
            }
        }

        TokenKind::Invalid("unterminated string literal".to_string())
    }

    fn read_char_literal(&mut self) -> TokenKind {
        // The starting `'` is already consumed.
        if let Some(c) = self.advance() {
            if c == '\\' {
                if let Some(esc) = self.advance() {
                    let parsed = match esc {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        '\\' => '\\',
                        '\'' => '\'',
                        '0' => '\0',
                        _ => esc,
                    };
                    if self.peek() == Some('\'') {
                        self.advance(); // consume ending `'`
                        return TokenKind::CharLiteral(parsed);
                    }
                }
            } else if self.peek() == Some('\'') {
                self.advance(); // consume ending `'`
                return TokenKind::CharLiteral(c);
            }
        }
        TokenKind::Invalid("invalid char literal".to_string())
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();

        let start_idx = self.byte_index;
        let start_line = self.line;
        let start_col = self.column;

        let kind = match self.advance() {
            None => TokenKind::Eof,
            Some(c) => match c {
                'a'..='z' | 'A'..='Z' | '_' => self.read_identifier(c),
                '0'..='9' => self.read_number(c),
                '"' => self.read_string_literal(),
                '\'' => self.read_char_literal(),

                // Symbols & Multi-character operators
                '=' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::EqEq
                    } else if self.peek() == Some('>') {
                        self.advance();
                        TokenKind::FatArrow
                    } else {
                        TokenKind::Assign
                    }
                }
                '+' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::PlusEq
                    } else {
                        TokenKind::Plus
                    }
                }
                '-' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::MinusEq
                    } else if self.peek() == Some('>') {
                        self.advance();
                        TokenKind::Arrow
                    } else {
                        TokenKind::Minus
                    }
                }
                '*' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::StarEq
                    } else {
                        TokenKind::Star
                    }
                }
                '/' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::SlashEq
                    } else {
                        TokenKind::Slash
                    }
                }
                '%' => TokenKind::Percent,

                '<' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::LtEq
                    } else if self.peek() == Some('<') {
                        self.advance();
                        TokenKind::Shl
                    } else {
                        TokenKind::Lt
                    }
                }
                '>' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::GtEq
                    } else if self.peek() == Some('>') {
                        self.advance();
                        TokenKind::Shr
                    } else {
                        TokenKind::Gt
                    }
                }
                '!' => {
                    if self.peek() == Some('=') {
                        self.advance();
                        TokenKind::NotEq
                    } else {
                        TokenKind::Not
                    }
                }
                '&' => {
                    if self.peek() == Some('&') {
                        self.advance();
                        TokenKind::AmpAmp
                    } else {
                        TokenKind::Amp
                    }
                }
                '|' => {
                    if self.peek() == Some('|') {
                        self.advance();
                        TokenKind::PipePipe
                    } else {
                        TokenKind::Pipe
                    }
                }
                '^' => TokenKind::Hat,

                '.' => TokenKind::Dot,
                '?' => TokenKind::Question,
                ':' => {
                    if self.peek() == Some(':') {
                        self.advance();
                        TokenKind::DoubleColon
                    } else {
                        TokenKind::Colon
                    }
                }
                ',' => TokenKind::Comma,

                '(' => TokenKind::OpenParen,
                ')' => TokenKind::CloseParen,
                '{' => TokenKind::OpenBrace,
                '}' => TokenKind::CloseBrace,
                '[' => TokenKind::OpenBracket,
                ']' => TokenKind::CloseBracket,

                _ => TokenKind::Invalid(c.to_string()),
            },
        };

        Token::new(kind, self.current_span(start_idx, start_line, start_col))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexer_identifiers_and_keywords() {
        let input = "let mut x = 10\nfn main() { return x }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token().kind, TokenKind::Let);
        assert_eq!(lexer.next_token().kind, TokenKind::Mut);
        assert_eq!(lexer.next_token().kind, TokenKind::Identifier("x".to_string()));
        assert_eq!(lexer.next_token().kind, TokenKind::Assign);
        assert_eq!(lexer.next_token().kind, TokenKind::IntLiteral(10));
        assert_eq!(lexer.next_token().kind, TokenKind::Fn);
        assert_eq!(lexer.next_token().kind, TokenKind::Identifier("main".to_string()));
        assert_eq!(lexer.next_token().kind, TokenKind::OpenParen);
        assert_eq!(lexer.next_token().kind, TokenKind::CloseParen);
        assert_eq!(lexer.next_token().kind, TokenKind::OpenBrace);
        assert_eq!(lexer.next_token().kind, TokenKind::Return);
        assert_eq!(lexer.next_token().kind, TokenKind::Identifier("x".to_string()));
        assert_eq!(lexer.next_token().kind, TokenKind::CloseBrace);
        assert_eq!(lexer.next_token().kind, TokenKind::Eof);
    }

    #[test]
    fn test_lexer_literals() {
        let input = "1_000 3.14159 \"hello \\n world\" 'c' true false";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token().kind, TokenKind::IntLiteral(1000));
        assert_eq!(lexer.next_token().kind, TokenKind::FloatLiteral(3.14159));
        assert_eq!(lexer.next_token().kind, TokenKind::StringLiteral("hello \n world".to_string()));
        assert_eq!(lexer.next_token().kind, TokenKind::CharLiteral('c'));
        assert_eq!(lexer.next_token().kind, TokenKind::BoolLiteral(true));
        assert_eq!(lexer.next_token().kind, TokenKind::BoolLiteral(false));
    }

    #[test]
    fn test_lexer_radix() {
        let input = "0x7F 0b1010 0o77";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token().kind, TokenKind::IntLiteral(127));
        assert_eq!(lexer.next_token().kind, TokenKind::IntLiteral(10));
        assert_eq!(lexer.next_token().kind, TokenKind::IntLiteral(63));
    }

    #[test]
    fn test_lexer_operators() {
        let input = "== != <= >= += -= -> :: && ||";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token().kind, TokenKind::EqEq);
        assert_eq!(lexer.next_token().kind, TokenKind::NotEq);
        assert_eq!(lexer.next_token().kind, TokenKind::LtEq);
        assert_eq!(lexer.next_token().kind, TokenKind::GtEq);
        assert_eq!(lexer.next_token().kind, TokenKind::PlusEq);
        assert_eq!(lexer.next_token().kind, TokenKind::MinusEq);
        assert_eq!(lexer.next_token().kind, TokenKind::Arrow);
        assert_eq!(lexer.next_token().kind, TokenKind::DoubleColon);
        assert_eq!(lexer.next_token().kind, TokenKind::AmpAmp);
        assert_eq!(lexer.next_token().kind, TokenKind::PipePipe);
    }

    #[test]
    fn test_lexer_span() {
        let input = "let mut x\n   y";
        let mut lexer = Lexer::new(input);

        let t1 = lexer.next_token();
        assert_eq!(t1.kind, TokenKind::Let);
        assert_eq!(t1.span, Span::new(0, 3, 1, 1));

        let t2 = lexer.next_token();
        assert_eq!(t2.kind, TokenKind::Mut);
        assert_eq!(t2.span, Span::new(4, 7, 1, 5));

        let t3 = lexer.next_token();
        assert_eq!(t3.kind, TokenKind::Identifier("x".to_string()));
        assert_eq!(t3.span, Span::new(8, 9, 1, 9));

        let t4 = lexer.next_token();
        assert_eq!(t4.kind, TokenKind::Identifier("y".to_string()));
        assert_eq!(t4.span, Span::new(13, 14, 2, 4));
    }
}
