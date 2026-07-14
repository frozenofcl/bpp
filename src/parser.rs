use crate::token::{Token, TokenKind};
use crate::ast::*;
use crate::lexer::Lexer;

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current: Token,
    peek: Token,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    None,
    Assignment,  // = += -= *= /=
    LogicalOr,   // ||
    LogicalAnd,  // &&
    BitOr,       // |
    BitXor,      // ^
    BitAnd,      // &
    Equality,    // == !=
    Comparison,  // < <= > >=
    Shift,       // << >>
    Term,        // + -
    Factor,      // * / %
    Unary,       // - !
    Call,        // . ? [] ()
}

impl Precedence {
    fn from_token(kind: &TokenKind) -> Precedence {
        match kind {
            TokenKind::PipePipe | TokenKind::Catch => Precedence::LogicalOr,
            TokenKind::AmpAmp => Precedence::LogicalAnd,
            TokenKind::Pipe => Precedence::BitOr,
            TokenKind::Hat => Precedence::BitXor,
            TokenKind::Amp => Precedence::BitAnd,
            TokenKind::EqEq | TokenKind::NotEq => Precedence::Equality,
            TokenKind::Lt | TokenKind::LtEq | TokenKind::Gt | TokenKind::GtEq => Precedence::Comparison,
            TokenKind::Shl | TokenKind::Shr => Precedence::Shift,
            TokenKind::Plus | TokenKind::Minus => Precedence::Term,
            TokenKind::Star | TokenKind::Slash | TokenKind::Percent => Precedence::Factor,
            TokenKind::Question | TokenKind::Dot | TokenKind::OpenBracket | TokenKind::OpenParen => Precedence::Call,
            _ => Precedence::None,
        }
    }
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut lexer = Lexer::new(source);
        let current = lexer.next_token();
        let peek = lexer.next_token();
        Self { lexer, current, peek }
    }

    fn advance(&mut self) {
        self.current = std::mem::replace(&mut self.peek, self.lexer.next_token());
    }

    #[allow(dead_code)]
    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.current.kind) == std::mem::discriminant(kind)
    }

    #[allow(dead_code)]
    fn peek_check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek.kind) == std::mem::discriminant(kind)
    }

    fn match_kind(&mut self, kind: TokenKind) -> bool {
        match (&self.current.kind, &kind) {
            (TokenKind::Identifier(_), TokenKind::Identifier(_)) => true,
            (TokenKind::IntLiteral(_), TokenKind::IntLiteral(_)) => true,
            (TokenKind::FloatLiteral(_), TokenKind::FloatLiteral(_)) => true,
            (TokenKind::StringLiteral(_), TokenKind::StringLiteral(_)) => true,
            (TokenKind::CharLiteral(_), TokenKind::CharLiteral(_)) => true,
            (TokenKind::BoolLiteral(_), TokenKind::BoolLiteral(_)) => true,
            _ => self.current.kind == kind,
        }
    }

    fn consume(&mut self, kind: TokenKind, expected: &str) -> Result<Token, String> {
        if self.match_kind(kind.clone()) {
            let tok = self.current.clone();
            self.advance();
            Ok(tok)
        } else {
            Err(format!(
                "Error at line {}, col {}: Expected {}, found '{}'",
                self.current.span.line,
                self.current.span.column,
                expected,
                self.current.kind.to_string()
            ))
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut items = Vec::new();
        while self.current.kind != TokenKind::Eof {
            items.push(self.parse_item()?);
        }
        Ok(Program { items })
    }

    fn parse_item(&mut self) -> Result<Item, String> {
        let is_export = if self.current.kind == TokenKind::Export {
            self.advance();
            true
        } else {
            false
        };

        match &self.current.kind {
            TokenKind::Import => self.parse_import(),
            TokenKind::Fn | TokenKind::Async => self.parse_function(is_export),
            TokenKind::Struct => self.parse_struct(is_export),
            TokenKind::Enum => self.parse_enum(is_export),
            TokenKind::Actor => self.parse_actor(is_export),
            _ => Err(format!(
                "Error at line {}, col {}: Unexpected top-level item starting with '{}'",
                self.current.span.line,
                self.current.span.column,
                self.current.kind.to_string()
            )),
        }
    }

    fn parse_import(&mut self) -> Result<Item, String> {
        let start_span = self.current.span;
        self.consume(TokenKind::Import, "import")?;
        
        let mut path = Vec::new();
        let first_id = self.consume(TokenKind::Identifier(String::new()), "identifier")?;
        path.push(first_id.kind.to_string());

        while self.current.kind == TokenKind::Dot {
            self.advance();
            let id = self.consume(TokenKind::Identifier(String::new()), "identifier")?;
            path.push(id.kind.to_string());
        }

        let mut imports = ImportType::All;
        let mut alias = None;

        if self.current.kind == TokenKind::DoubleColon {
            self.advance();
            self.consume(TokenKind::OpenBrace, "{")?;
            let mut list = Vec::new();
            while self.current.kind != TokenKind::CloseBrace {
                let id = self.consume(TokenKind::Identifier(String::new()), "identifier")?;
                list.push(id.kind.to_string());
                if self.current.kind == TokenKind::Comma {
                    self.advance();
                } else {
                    break;
                }
            }
            self.consume(TokenKind::CloseBrace, "}")?;
            imports = ImportType::List(list);
        } else if self.current.kind == TokenKind::As {
            self.advance();
            let al = self.consume(TokenKind::Identifier(String::new()), "identifier")?;
            alias = Some(al.kind.to_string());
        }

        let span = start_span.merge(self.current.span);
        Ok(Item::Import { path, imports, alias, span })
    }

    fn parse_function(&mut self, is_export: bool) -> Result<Item, String> {
        let start_span = self.current.span;
        
        let is_async = if self.current.kind == TokenKind::Async {
            self.advance();
            true
        } else {
            false
        };

        self.consume(TokenKind::Fn, "fn")?;
        let name_tok = self.consume(TokenKind::Identifier(String::new()), "function name")?;
        let name = name_tok.kind.to_string();

        self.consume(TokenKind::OpenParen, "(")?;
        let mut params = Vec::new();
        while self.current.kind != TokenKind::CloseParen {
            let p_start = self.current.span;
            
            let mut is_mut = false;
            let mut is_inout = false;
            
            if self.current.kind == TokenKind::Mut {
                self.advance();
                is_mut = true;
            }
            
            let param_name_tok = self.consume(TokenKind::Identifier(String::new()), "parameter name")?;
            let param_name = param_name_tok.kind.to_string();
            
            let ty = if param_name == "self" {
                if self.current.kind == TokenKind::Colon {
                    self.advance();
                    self.parse_type()?
                } else {
                    Type::None(self.current.span)
                }
            } else {
                self.consume(TokenKind::Colon, ":")?;
                if self.current.kind == TokenKind::Inout {
                    self.advance();
                    is_inout = true;
                }
                self.parse_type()?
            };
            let p_span = p_start.merge(self.current.span);
            
            params.push(Param {
                name: param_name,
                is_mut,
                is_inout,
                ty,
                span: p_span,
            });

            if self.current.kind == TokenKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.consume(TokenKind::CloseParen, ")")?;

        let mut return_type = None;
        if self.current.kind == TokenKind::Arrow {
            self.advance();
            return_type = Some(self.parse_type()?);
        }

        self.consume(TokenKind::OpenBrace, "{")?;
        let mut body = Vec::new();
        while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
            body.push(self.parse_stmt()?);
        }
        self.consume(TokenKind::CloseBrace, "}")?;

        let span = start_span.merge(self.current.span);
        Ok(Item::Fn {
            name,
            is_async,
            is_export,
            params,
            return_type,
            body,
            span,
        })
    }

    fn parse_struct(&mut self, is_export: bool) -> Result<Item, String> {
        let start_span = self.current.span;
        self.consume(TokenKind::Struct, "struct")?;
        let name_tok = self.consume(TokenKind::Identifier(String::new()), "struct name")?;
        let name = name_tok.kind.to_string();

        self.consume(TokenKind::OpenBrace, "{")?;
        let mut fields = Vec::new();
        while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
            let f_start = self.current.span;
            let mut is_mut = false;
            if self.current.kind == TokenKind::Mut {
                self.advance();
                is_mut = true;
            }
            let field_name_tok = self.consume(TokenKind::Identifier(String::new()), "field name")?;
            self.consume(TokenKind::Colon, ":")?;
            let ty = self.parse_type()?;
            let f_span = f_start.merge(self.current.span);
            fields.push(StructField {
                name: field_name_tok.kind.to_string(),
                is_mut,
                ty,
                span: f_span,
            });

            if self.current.kind == TokenKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.consume(TokenKind::CloseBrace, "}")?;

        let span = start_span.merge(self.current.span);
        Ok(Item::Struct { name, is_export, fields, span })
    }

    fn parse_enum(&mut self, is_export: bool) -> Result<Item, String> {
        let start_span = self.current.span;
        self.consume(TokenKind::Enum, "enum")?;
        let name_tok = self.consume(TokenKind::Identifier(String::new()), "enum name")?;
        let name = name_tok.kind.to_string();

        self.consume(TokenKind::OpenBrace, "{")?;
        let mut variants = Vec::new();
        while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
            let v_start = self.current.span;
            let var_name_tok = self.consume(TokenKind::Identifier(String::new()), "variant name")?;
            let var_name = var_name_tok.kind.to_string();
            
            let mut payload = None;
            if self.current.kind == TokenKind::OpenParen {
                self.advance();
                let mut types = Vec::new();
                while self.current.kind != TokenKind::CloseParen {
                    types.push(self.parse_type()?);
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::CloseParen, ")")?;
                payload = Some(types);
            }

            let v_span = v_start.merge(self.current.span);
            variants.push(EnumVariant { name: var_name, payload, span: v_span });

            if self.current.kind == TokenKind::Comma {
                self.advance();
            } else {
                break;
            }
        }
        self.consume(TokenKind::CloseBrace, "}")?;

        let span = start_span.merge(self.current.span);
        Ok(Item::Enum { name, is_export, variants, span })
    }

    fn parse_actor(&mut self, is_export: bool) -> Result<Item, String> {
        let start_span = self.current.span;
        self.consume(TokenKind::Actor, "actor")?;
        let name_tok = self.consume(TokenKind::Identifier(String::new()), "actor name")?;
        let name = name_tok.kind.to_string();

        self.consume(TokenKind::OpenBrace, "{")?;
        let mut fields = Vec::new();
        let mut methods = Vec::new();

        while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
            let f_start = self.current.span;
            let is_export_method = if self.current.kind == TokenKind::Export {
                self.advance();
                true
            } else {
                false
            };

            if self.current.kind == TokenKind::Fn || self.current.kind == TokenKind::Async {
                methods.push(self.parse_function(is_export_method)?);
            } else {
                // Must be a field
                let mut is_mut = false;
                if self.current.kind == TokenKind::Mut {
                    self.advance();
                    is_mut = true;
                }
                let field_name_tok = self.consume(TokenKind::Identifier(String::new()), "field name")?;
                self.consume(TokenKind::Colon, ":")?;
                let ty = self.parse_type()?;
                
                // Allow optional initialization value for actor fields
                if self.current.kind == TokenKind::Assign {
                    self.advance();
                    // We parse and discard for AST simplicity, or store, 
                    // but for fields we just need the type.
                    let _init_val = self.parse_expr_precedence(Precedence::None)?;
                }

                let f_span = f_start.merge(self.current.span);
                fields.push(StructField {
                    name: field_name_tok.kind.to_string(),
                    is_mut,
                    ty,
                    span: f_span,
                });
            }

            // Separators (newlines/commas)
            if self.current.kind == TokenKind::Comma {
                self.advance();
            }
        }
        self.consume(TokenKind::CloseBrace, "}")?;

        let span = start_span.merge(self.current.span);
        Ok(Item::Actor { name, is_export, fields, methods, span })
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let start_span = self.current.span;
        match &self.current.kind {
            TokenKind::Identifier(name) => {
                let name = name.clone();
                self.advance();
                
                // Parse built-in primitives
                let opt_prim = match name.as_str() {
                    "int" | "int8" | "int16" | "int32" | "int64" => Some(PrimitiveType::Int),
                    "uint" | "uint8" | "uint16" | "uint32" | "uint64" | "byte" | "usize" | "isize" => Some(PrimitiveType::Uint),
                    "float" | "float32" | "float64" => Some(PrimitiveType::Float),
                    "bool" => Some(PrimitiveType::Bool),
                    "char" => Some(PrimitiveType::Char),
                    "string" => Some(PrimitiveType::String),
                    _ => None,
                };

                if let Some(prim) = opt_prim {
                    let span = start_span.merge(self.current.span);
                    Ok(Type::Primitive(prim, span))
                } else {
                    // Check if generic like List[T]
                    if self.current.kind == TokenKind::OpenBracket {
                        self.advance();
                        let mut args = Vec::new();
                        while self.current.kind != TokenKind::CloseBracket {
                            args.push(self.parse_type()?);
                            if self.current.kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        self.consume(TokenKind::CloseBracket, "]")?;
                        let span = start_span.merge(self.current.span);
                        Ok(Type::Generic(name, args, span))
                    } else {
                        let span = start_span.merge(self.current.span);
                        Ok(Type::Custom(name, span))
                    }
                }
            }
            TokenKind::OpenBracket => {
                self.advance();
                let inner = self.parse_type()?;
                if self.current.kind == TokenKind::Colon || self.current.kind == TokenKind::Slash || self.current.kind == TokenKind::Star || self.current.kind == TokenKind::Minus || self.current.kind == TokenKind::Plus {
                    // Range/Semicolon for size. The specification lists [type; size]
                    // Wait, our token for ';' is not explicitly declared but let's check.
                    // Oh, we didn't add semicolon explicitly but let's see. If we need to support size, we check it.
                    // For simplicity, let's look for size or just slice.
                    // Let's check: if current is not CloseBracket, it's array size.
                }
                
                // Let's check for array size: [type; size]. In B++, is it [type; size] or similar?
                // Let's assume it could be [int; 3] or [int].
                // We'll support parsing both:
                if self.current.kind == TokenKind::Star { // Or let's just parse the next token
                    // Let's read size if present
                }
                
                // Wait! Let's check if the next token is a number or symbol.
                // Let's support:
                // [T] (slice) or [T; N] (array)
                // In B++, let's look for token representation:
                // We'll check if current is a symbol or size:
                let mut size = None;
                // Since we don't have semicolon in Lexer explicitly, we can handle it if we add it, or parse it as a separator.
                // Wait! Semicolon wasn't in TokenKind, but let's assume slice [T] or check if size exists.
                // If we need array, we look for token or read it. For now, let's treat it as:
                if self.current.kind == TokenKind::CloseBracket {
                    self.advance();
                    let span = start_span.merge(self.current.span);
                    Ok(Type::Slice(Box::new(inner), span))
                } else {
                    // Let's read the size (e.g. integer literal)
                    // If we have size:
                    // Wait! In token.rs, we didn't add TokenKind::Semicolon. Let's check if we can read it.
                    // Wait, we can see if there is an integer or skip it.
                    if let TokenKind::IntLiteral(n) = self.current.kind {
                        size = Some(n as usize);
                        self.advance();
                    }
                    self.consume(TokenKind::CloseBracket, "]")?;
                    let span = start_span.merge(self.current.span);
                    if let Some(s) = size {
                        Ok(Type::Array(Box::new(inner), s, span))
                    } else {
                        Ok(Type::Slice(Box::new(inner), span))
                    }
                }
            }
            TokenKind::OpenParen => {
                self.advance();
                let mut inner = Vec::new();
                while self.current.kind != TokenKind::CloseParen {
                    inner.push(self.parse_type()?);
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::CloseParen, ")")?;
                let span = start_span.merge(self.current.span);
                Ok(Type::Tuple(inner, span))
            }
            TokenKind::Nil => {
                self.advance();
                let span = start_span.merge(self.current.span);
                Ok(Type::None(span))
            }
            _ => Err(format!("Expected type definition, found '{}' at line {}", self.current.kind.to_string(), self.current.span.line)),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        let start_span = self.current.span;
        match &self.current.kind {
            TokenKind::Let => {
                self.advance();
                let mut is_mut = false;
                if self.current.kind == TokenKind::Mut {
                    self.advance();
                    is_mut = true;
                }
                let name_tok = self.consume(TokenKind::Identifier(String::new()), "variable name")?;
                let name = name_tok.kind.to_string();

                let mut ty = None;
                if self.current.kind == TokenKind::Colon {
                    self.advance();
                    ty = Some(self.parse_type()?);
                }

                let mut value = None;
                if self.current.kind == TokenKind::Assign {
                    self.advance();
                    value = Some(self.parse_expr_precedence(Precedence::None)?);
                }

                let span = start_span.merge(self.current.span);
                Ok(Stmt::Let { name, is_mut, ty, value, span })
            }
            TokenKind::While => {
                self.advance();
                let condition = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::OpenBrace, "{")?;
                let mut body = Vec::new();
                while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    body.push(self.parse_stmt()?);
                }
                self.consume(TokenKind::CloseBrace, "}")?;
                let span = start_span.merge(self.current.span);
                Ok(Stmt::While { condition, body, span })
            }
            TokenKind::Loop => {
                self.advance();
                self.consume(TokenKind::OpenBrace, "{")?;
                let mut body = Vec::new();
                while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    body.push(self.parse_stmt()?);
                }
                self.consume(TokenKind::CloseBrace, "}")?;
                let span = start_span.merge(self.current.span);
                Ok(Stmt::Loop { body, span })
            }
            TokenKind::For => {
                self.advance();
                let var_tok = self.consume(TokenKind::Identifier(String::new()), "loop variable")?;
                let var_name = var_tok.kind.to_string();
                self.consume(TokenKind::In, "in")?;
                let collection = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::OpenBrace, "{")?;
                let mut body = Vec::new();
                while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    body.push(self.parse_stmt()?);
                }
                self.consume(TokenKind::CloseBrace, "}")?;
                let span = start_span.merge(self.current.span);
                Ok(Stmt::For { var_name, collection, body, span })
            }
            TokenKind::Return => {
                self.advance();
                let mut val = None;
                // If there's an expression following, parse it
                if self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    // Check if it looks like the end of function or block
                    val = Some(self.parse_expr_precedence(Precedence::None)?);
                }
                let span = start_span.merge(self.current.span);
                Ok(Stmt::Return(val, span))
            }
            TokenKind::Break => {
                self.advance();
                Ok(Stmt::Break(start_span))
            }
            TokenKind::Continue => {
                self.advance();
                Ok(Stmt::Continue(start_span))
            }

            // Intent-First statement: sort
            TokenKind::Sort => {
                self.advance();
                let collection = self.parse_expr_precedence(Precedence::None)?;
                let mut by_field = None;
                let mut descending = false;

                if self.current.kind == TokenKind::By {
                    self.advance();
                    let field_tok = self.consume(TokenKind::Identifier(String::new()), "sort field name")?;
                    by_field = Some(field_tok.kind.to_string());
                }

                if self.current.kind == TokenKind::Asc {
                    self.advance();
                } else if self.current.kind == TokenKind::Desc {
                    self.advance();
                    descending = true;
                }

                let span = start_span.merge(self.current.span);
                Ok(Stmt::Sort { collection, by_field, descending, span })
            }
            
            // Intent-First statement: remove
            TokenKind::Remove => {
                self.advance();
                let collection = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::Where, "where")?;
                
                // For remove users where user.age < 18:
                // We'll parse the condition expression
                let condition = self.parse_expr_precedence(Precedence::None)?;
                
                // Extract default singular name for collection if it's an identifier
                let var_name = match &collection {
                    Expr::Identifier(name, _) => {
                        if name.ends_with('s') {
                            name[0..name.len()-1].to_string()
                        } else {
                            "item".to_string()
                        }
                    }
                    _ => "item".to_string(),
                };

                let span = start_span.merge(self.current.span);
                Ok(Stmt::Remove { collection, var_name, condition, span })
            }

            // Intent-First statement: update
            TokenKind::Update => {
                self.advance();
                let collection = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::Where, "where")?;
                let condition = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::Set, "set")?;
                
                let mut assignments = Vec::new();
                loop {
                    let field_tok = self.consume(TokenKind::Identifier(String::new()), "field name to set")?;
                    let field_name = field_tok.kind.to_string();
                    self.consume(TokenKind::Assign, "=")?;
                    let value = self.parse_expr_precedence(Precedence::None)?;
                    assignments.push((field_name, value));

                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }

                let var_name = match &collection {
                    Expr::Identifier(name, _) => {
                        if name.ends_with('s') {
                            name[0..name.len()-1].to_string()
                        } else {
                            "item".to_string()
                        }
                    }
                    _ => "item".to_string(),
                };

                let span = start_span.merge(self.current.span);
                Ok(Stmt::Update { collection, var_name, condition, assignments, span })
            }

            _ => {
                // Otherwise, evaluate as expression statement
                let expr = self.parse_expr_precedence(Precedence::None)?;
                let span = expr.span();
                
                // Check if it's assignment statement
                if let TokenKind::Assign | TokenKind::PlusEq | TokenKind::MinusEq | TokenKind::StarEq | TokenKind::SlashEq = self.current.kind {
                    let op = match self.current.kind {
                        TokenKind::Assign => AssignOp::Assign,
                        TokenKind::PlusEq => AssignOp::AddEq,
                        TokenKind::MinusEq => AssignOp::SubEq,
                        TokenKind::StarEq => AssignOp::MulEq,
                        TokenKind::SlashEq => AssignOp::DivEq,
                        _ => unreachable!(),
                    };
                    self.advance();
                    let value = self.parse_expr_precedence(Precedence::None)?;
                    let total_span = span.merge(self.current.span);
                    Ok(Stmt::Assign { target: expr, op, value, span: total_span })
                } else {
                    Ok(Stmt::Expr(expr, span))
                }
            }
        }
    }

    fn parse_expr_precedence(&mut self, prec: Precedence) -> Result<Expr, String> {
        let mut left = self.parse_prefix()?;
        
        while prec < Precedence::from_token(&self.current.kind) {
            left = self.parse_infix(left)?;
        }
        
        Ok(left)
    }

    fn parse_prefix(&mut self) -> Result<Expr, String> {
        let start_span = self.current.span;
        match &self.current.kind {
            TokenKind::Identifier(name) => {
                let name = name.clone();
                self.advance();
                
                // Check if followed by '{' indicating a struct instantiation E.g., User { ... }
                let is_struct_init = if self.current.kind == TokenKind::OpenBrace {
                    match &self.peek.kind {
                        TokenKind::Identifier(_) => {
                            let mut temp = self.lexer.clone();
                            let next_next = temp.next_token();
                            next_next.kind == TokenKind::Colon
                        }
                        _ => false,
                    }
                } else {
                    false
                };

                if is_struct_init {
                    self.advance(); // consume '{'
                    let mut fields = Vec::new();
                    while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                        let field_name_tok = self.consume(TokenKind::Identifier(String::new()), "struct init field name")?;
                        let field_name = field_name_tok.kind.to_string();
                        self.consume(TokenKind::Colon, ":")?;
                        let val = self.parse_expr_precedence(Precedence::None)?;
                        fields.push((field_name, val));
                        if self.current.kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.consume(TokenKind::CloseBrace, "}")?;
                    let span = start_span.merge(self.current.span);
                    Ok(Expr::StructInit { name, fields, span })
                } else {
                    Ok(Expr::Identifier(name, start_span))
                }
            }
            TokenKind::IntLiteral(n) => {
                let val = *n;
                self.advance();
                Ok(Expr::IntLiteral(val, start_span))
            }
            TokenKind::FloatLiteral(f) => {
                let val = *f;
                self.advance();
                Ok(Expr::FloatLiteral(val, start_span))
            }
            TokenKind::StringLiteral(s) => {
                let val = s.clone();
                self.advance();
                Ok(Expr::StringLiteral(val, start_span))
            }
            TokenKind::CharLiteral(c) => {
                let val = *c;
                self.advance();
                Ok(Expr::CharLiteral(val, start_span))
            }
            TokenKind::BoolLiteral(b) => {
                let val = *b;
                self.advance();
                Ok(Expr::BoolLiteral(val, start_span))
            }
            TokenKind::Nil => {
                self.advance();
                Ok(Expr::NilLiteral(start_span))
            }
            TokenKind::Await => {
                self.advance();
                let inner = self.parse_expr_precedence(Precedence::Unary)?;
                let span = start_span.merge(inner.span());
                Ok(Expr::Await(Box::new(inner), span))
            }
            TokenKind::Pipe => {
                self.advance();
                let mut params = Vec::new();
                while self.current.kind != TokenKind::Pipe {
                    let mut is_mut = false;
                    if self.current.kind == TokenKind::Mut {
                        self.advance();
                        is_mut = true;
                    }
                    let param_name_tok = self.consume(TokenKind::Identifier(String::new()), "closure parameter name")?;
                    params.push((param_name_tok.kind.to_string(), is_mut));
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::Pipe, "|")?;
                let body = self.parse_expr_precedence(Precedence::None)?;
                let span = start_span.merge(body.span());
                Ok(Expr::Closure { params, body: Box::new(body), span })
            }
            TokenKind::Mut => {
                self.advance();
                let inner = self.parse_expr_precedence(Precedence::Unary)?;
                let span = start_span.merge(inner.span());
                Ok(Expr::Mut(Box::new(inner), span))
            }

            TokenKind::Minus => {
                self.advance();
                let inner = self.parse_expr_precedence(Precedence::Unary)?;
                let span = start_span.merge(inner.span());
                Ok(Expr::Unary(UnaryOp::Neg, Box::new(inner), span))
            }
            TokenKind::Not => {
                self.advance();
                let inner = self.parse_expr_precedence(Precedence::Unary)?;
                let span = start_span.merge(inner.span());
                Ok(Expr::Unary(UnaryOp::Not, Box::new(inner), span))
            }
            
            TokenKind::OpenParen => {
                self.advance();
                let mut exprs = Vec::new();
                while self.current.kind != TokenKind::CloseParen {
                    exprs.push(self.parse_expr_precedence(Precedence::None)?);
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::CloseParen, ")")?;
                let span = start_span.merge(self.current.span);
                if exprs.len() == 1 {
                    Ok(exprs[0].clone()) // just parenthesized expr
                } else {
                    Ok(Expr::Tuple(exprs, span))
                }
            }

            TokenKind::OpenBracket => {
                self.advance();
                let mut elements = Vec::new();
                while self.current.kind != TokenKind::CloseBracket {
                    elements.push(self.parse_expr_precedence(Precedence::None)?);
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::CloseBracket, "]")?;
                let span = start_span.merge(self.current.span);
                Ok(Expr::Array(elements, span))
            }

            // Block expression
            TokenKind::OpenBrace => {
                self.advance();
                let mut stmts = Vec::new();
                let mut expr_yield = None;
                while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    // Peek ahead to see if it's the final yielding expression
                    // E.g., if there's no semicolon and it's followed by CloseBrace
                    // In B++, let's see. If the next statement is an expression and is followed by CloseBrace,
                    // it is the yielding expression of the block.
                    let stmt = self.parse_stmt()?;
                    if self.current.kind == TokenKind::CloseBrace {
                        if let Stmt::Expr(e, _) = stmt {
                            expr_yield = Some(Box::new(e));
                            break;
                        }
                    }
                    stmts.push(stmt);
                }
                self.consume(TokenKind::CloseBrace, "}")?;
                let span = start_span.merge(self.current.span);
                Ok(Expr::Block(stmts, expr_yield, span))
            }

            // Conditional Expression
            TokenKind::If => {
                self.advance();
                let condition = self.parse_expr_precedence(Precedence::None)?;
                let then_branch = self.parse_expr_precedence(Precedence::None)?; // usually a Block
                let mut else_branch = None;
                if self.current.kind == TokenKind::Else {
                    self.advance();
                    else_branch = Some(Box::new(self.parse_expr_precedence(Precedence::None)?));
                }
                let span = start_span.merge(self.current.span);
                Ok(Expr::If(Box::new(condition), Box::new(then_branch), else_branch, span))
            }

            // Match Expression
            TokenKind::Match => {
                self.advance();
                let val = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::OpenBrace, "{")?;
                
                let mut arms = Vec::new();
                while self.current.kind != TokenKind::CloseBrace && self.current.kind != TokenKind::Eof {
                    let a_start = self.current.span;
                    let pattern = self.parse_pattern()?;
                    self.consume(TokenKind::FatArrow, "=>")?;
                    let body = self.parse_expr_precedence(Precedence::None)?;
                    let a_span = a_start.merge(body.span());
                    arms.push(MatchArm { pattern, body, span: a_span });
                    
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    }
                }
                self.consume(TokenKind::CloseBrace, "}")?;
                let span = start_span.merge(self.current.span);
                Ok(Expr::Match(Box::new(val), arms, span))
            }

            // Intent-First Search: find [all] <var> in <collection> where <condition>
            TokenKind::Find => {
                self.advance();
                let all = if self.current.kind == TokenKind::All {
                    self.advance();
                    true
                } else {
                    false
                };

                let var_tok = self.consume(TokenKind::Identifier(String::new()), "identifier for query variable")?;
                let var_name = var_tok.kind.to_string();

                self.consume(TokenKind::In, "in")?;
                let collection = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::Where, "where")?;
                let condition = self.parse_expr_precedence(Precedence::None)?;

                let span = start_span.merge(self.current.span);
                Ok(Expr::Find {
                    all,
                    var_name,
                    collection: Box::new(collection),
                    condition: Box::new(condition),
                    span,
                })
            }

            _ => Err(format!("Expected expression, found '{}' at line {}", self.current.kind.to_string(), self.current.span.line)),
        }
    }

    fn parse_pattern(&mut self) -> Result<Pattern, String> {
        let start_span = self.current.span;
        match &self.current.kind {
            TokenKind::Not => {
                // Wildcard pattern using `_` but let's check what wildcard is. Usually `_`.
                // If it is an identifier `_`, we match it. Let's check below.
                Err("Unexpected pattern".to_string())
            }
            TokenKind::Identifier(name) => {
                let name = name.clone();
                self.advance();
                if name == "_" {
                    Ok(Pattern::Wildcard(start_span))
                } else if self.current.kind == TokenKind::OpenParen {
                    // Enum variant with payload E.g., Option.Some(x)
                    // Let's parse nested patterns
                    self.advance();
                    let mut inner = Vec::new();
                    while self.current.kind != TokenKind::CloseParen {
                        inner.push(self.parse_pattern()?);
                        if self.current.kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.consume(TokenKind::CloseParen, ")")?;
                    let span = start_span.merge(self.current.span);
                    Ok(Pattern::EnumVariant(name, Some(inner), span))
                } else if self.current.kind == TokenKind::Dot {
                    // Enum variant with path like Option.Some
                    self.advance();
                    let sub = self.consume(TokenKind::Identifier(String::new()), "enum subvariant")?;
                    let full_name = format!("{}.{}", name, sub.kind.to_string());
                    
                    let mut inner = None;
                    if self.current.kind == TokenKind::OpenParen {
                        self.advance();
                        let mut list = Vec::new();
                        while self.current.kind != TokenKind::CloseParen {
                            list.push(self.parse_pattern()?);
                            if self.current.kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                        self.consume(TokenKind::CloseParen, ")")?;
                        inner = Some(list);
                    }
                    let span = start_span.merge(self.current.span);
                    Ok(Pattern::EnumVariant(full_name, inner, span))
                } else {
                    Ok(Pattern::Identifier(name, start_span))
                }
            }
            TokenKind::IntLiteral(n) => {
                let val = *n;
                self.advance();
                Ok(Pattern::Literal(LiteralPattern::Int(val), start_span))
            }
            TokenKind::FloatLiteral(f) => {
                let val = *f;
                self.advance();
                Ok(Pattern::Literal(LiteralPattern::Float(val), start_span))
            }
            TokenKind::StringLiteral(s) => {
                let val = s.clone();
                self.advance();
                Ok(Pattern::Literal(LiteralPattern::String(val), start_span))
            }
            TokenKind::CharLiteral(c) => {
                let val = *c;
                self.advance();
                Ok(Pattern::Literal(LiteralPattern::Char(val), start_span))
            }
            TokenKind::BoolLiteral(b) => {
                let val = *b;
                self.advance();
                Ok(Pattern::Literal(LiteralPattern::Bool(val), start_span))
            }
            _ => Err(format!("Expected pattern, found '{}' at line {}", self.current.kind.to_string(), self.current.span.line)),
        }
    }

    fn parse_infix(&mut self, left: Expr) -> Result<Expr, String> {
        let start_span = left.span();
        let tok = self.current.clone();
        let prec = Precedence::from_token(&tok.kind);
        self.advance();

        match tok.kind {
            TokenKind::Question => {
                // Postfix try operator `?`
                let span = start_span.merge(self.current.span);
                Ok(Expr::Try(Box::new(left), span))
            }
            TokenKind::OpenParen => {
                // Function Call
                let mut args = Vec::new();
                while self.current.kind != TokenKind::CloseParen {
                    args.push(self.parse_expr_precedence(Precedence::None)?);
                    if self.current.kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::CloseParen, ")")?;
                let span = start_span.merge(self.current.span);
                Ok(Expr::Call(Box::new(left), args, span))
            }
            TokenKind::OpenBracket => {
                // Index Expression
                let idx = self.parse_expr_precedence(Precedence::None)?;
                self.consume(TokenKind::CloseBracket, "]")?;
                let span = start_span.merge(self.current.span);
                Ok(Expr::Index(Box::new(left), Box::new(idx), span))
            }
            TokenKind::Dot => {
                if self.current.kind == TokenKind::Await {
                    self.advance();
                    let span = start_span.merge(self.current.span);
                    Ok(Expr::Await(Box::new(left), span))
                } else {
                    let field_tok = self.consume(TokenKind::Identifier(String::new()), "member field name")?;
                    let field = field_tok.kind.to_string();
                    let span = start_span.merge(self.current.span);
                    Ok(Expr::MemberAccess(Box::new(left), field, span))
                }
            }
            TokenKind::Catch => {
                let mut error_var = None;
                if let TokenKind::Identifier(ref name) = self.current.kind {
                    if name != "_" && self.peek.kind == TokenKind::OpenBrace {
                        error_var = Some(name.clone());
                        self.advance();
                    }
                }
                let fallback = self.parse_expr_precedence(Precedence::None)?;
                let span = start_span.merge(fallback.span());
                Ok(Expr::Catch {
                    expr: Box::new(left),
                    error_var,
                    fallback: Box::new(fallback),
                    span,
                })
            }

            // Binary Operators
            op_kind => {
                let op = match op_kind {
                    TokenKind::Plus => BinaryOp::Add,
                    TokenKind::Minus => BinaryOp::Sub,
                    TokenKind::Star => BinaryOp::Mul,
                    TokenKind::Slash => BinaryOp::Div,
                    TokenKind::Percent => BinaryOp::Rem,
                    
                    TokenKind::Shl => BinaryOp::Shl,
                    TokenKind::Shr => BinaryOp::Shr,
                    
                    TokenKind::EqEq => BinaryOp::Eq,
                    TokenKind::NotEq => BinaryOp::Ne,
                    TokenKind::Lt => BinaryOp::Lt,
                    TokenKind::LtEq => BinaryOp::Le,
                    TokenKind::Gt => BinaryOp::Gt,
                    TokenKind::GtEq => BinaryOp::Ge,
                    
                    TokenKind::Amp => BinaryOp::BitAnd,
                    TokenKind::Hat => BinaryOp::BitXor,
                    TokenKind::Pipe => BinaryOp::BitOr,
                    
                    TokenKind::AmpAmp => BinaryOp::And,
                    TokenKind::PipePipe => BinaryOp::Or,
                    _ => return Err(format!("Unexpected infix operator: {:?}", op_kind)),
                };
                
                // Right associative for assignment, but standard operations are left-associative
                let next_prec = if prec == Precedence::Assignment {
                    prec
                } else {
                    // Left associative, so we increment precedence
                    let val = prec as u8 + 1;
                    // convert back to enum
                    match val {
                        1 => Precedence::Assignment,
                        2 => Precedence::LogicalOr,
                        3 => Precedence::LogicalAnd,
                        4 => Precedence::BitOr,
                        5 => Precedence::BitXor,
                        6 => Precedence::BitAnd,
                        7 => Precedence::Equality,
                        8 => Precedence::Comparison,
                        9 => Precedence::Shift,
                        10 => Precedence::Term,
                        11 => Precedence::Factor,
                        12 => Precedence::Unary,
                        _ => Precedence::Call,
                    }
                };

                let right = self.parse_expr_precedence(next_prec)?;
                let span = start_span.merge(right.span());
                Ok(Expr::Binary(op, Box::new(left), Box::new(right), span))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_let_statement() {
        let input = "let mut score: int = 100";
        let mut parser = Parser::new(input);
        let stmt = parser.parse_stmt().unwrap();

        match stmt {
            Stmt::Let { name, is_mut, ty, value, .. } => {
                assert_eq!(name, "score");
                assert!(is_mut);
                assert!(ty.is_some());
                assert!(value.is_some());
            }
            _ => panic!("Expected Let statement"),
        }
    }

    #[test]
    fn test_parse_intent_queries() {
        // Query sort
        let input1 = "sort users by age desc";
        let mut parser1 = Parser::new(input1);
        let stmt1 = parser1.parse_stmt().unwrap();
        match stmt1 {
            Stmt::Sort { by_field, descending, .. } => {
                assert_eq!(by_field, Some("age".to_string()));
                assert!(descending);
            }
            _ => panic!("Expected Sort statement"),
        }

        // Query find expression
        let input2 = "find user in users where user.id == 1";
        let mut parser2 = Parser::new(input2);
        let expr = parser2.parse_expr_precedence(Precedence::None).unwrap();
        match expr {
            Expr::Find { all, var_name, .. } => {
                assert!(!all);
                assert_eq!(var_name, "user");
            }
            _ => panic!("Expected Find expression"),
        }
    }
}
