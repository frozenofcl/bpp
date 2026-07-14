use std::collections::{HashMap, HashSet};
use crate::ast::Type;
use crate::hir::{HirProgram, HirItem, HirStmt, HirExpr, HirFunction, HirParam};
use crate::token::Span;
use crate::error::{Diagnostic, ErrorCode};

#[derive(Debug, Clone)]
pub enum SymbolKind {
    Variable { is_mut: bool, ty: Type },
    Function { is_async: bool, params: Vec<Type>, return_type: Type },
    Struct { fields: HashMap<String, Type> },
    Enum { variants: HashMap<String, Vec<Type>> },
    Actor { fields: HashMap<String, Type>, methods: HashMap<String, (Vec<Type>, Type, bool)> }, // params, return_type, is_async
}

pub struct Resolver {
    filename: String,
    source: String,
    // Stack of local scopes (variable name -> details)
    scopes: Vec<HashMap<String, SymbolKind>>,
    // Global declarations
    pub globals: HashMap<String, SymbolKind>,
    // Builtin names
    builtins: HashSet<String>,
}

impl Resolver {
    pub fn new(filename: String, source: String) -> Self {
        let mut globals = HashMap::new();
        let mut builtins = HashSet::new();

        // Register primitive type names as builtins
        builtins.insert("int".to_string());
        builtins.insert("int8".to_string());
        builtins.insert("int16".to_string());
        builtins.insert("int32".to_string());
        builtins.insert("int64".to_string());
        builtins.insert("uint".to_string());
        builtins.insert("uint8".to_string());
        builtins.insert("uint16".to_string());
        builtins.insert("uint32".to_string());
        builtins.insert("uint64".to_string());
        builtins.insert("byte".to_string());
        builtins.insert("usize".to_string());
        builtins.insert("isize".to_string());
        builtins.insert("float".to_string());
        builtins.insert("float32".to_string());
        builtins.insert("float64".to_string());
        builtins.insert("bool".to_string());
        builtins.insert("char".to_string());
        builtins.insert("string".to_string());
        builtins.insert("nil".to_string());
        builtins.insert("Option".to_string());
        builtins.insert("Result".to_string());
        builtins.insert("Self".to_string());

        // Register default built-in functions
        globals.insert(
            "print".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![Type::Primitive(crate::ast::PrimitiveType::String, Span::default())],
                return_type: Type::None(Span::default()),
            },
        );
        globals.insert(
            "println".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![Type::Primitive(crate::ast::PrimitiveType::String, Span::default())],
                return_type: Type::None(Span::default()),
            },
        );
        globals.insert(
            "readln".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![],
                return_type: Type::Generic(
                    "Result".to_string(),
                    vec![
                        Type::Primitive(crate::ast::PrimitiveType::String, Span::default()),
                        Type::Primitive(crate::ast::PrimitiveType::String, Span::default()),
                    ],
                    Span::default(),
                ),
            },
        );
        globals.insert(
            "shared".to_string(),
            SymbolKind::Variable {
                is_mut: false,
                ty: Type::Custom("Module".to_string(), Span::default()),
            },
        );

        // Option variants and constructor
        let mut option_variants = HashMap::new();
        option_variants.insert("Some".to_string(), vec![Type::None(Span::default())]);
        option_variants.insert("None".to_string(), vec![]);
        globals.insert("Option".to_string(), SymbolKind::Enum { variants: option_variants });

        globals.insert(
            "Some".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![Type::None(Span::default())],
                return_type: Type::Generic("Option".to_string(), vec![], Span::default()),
            },
        );

        // Result variants and constructors
        let mut result_variants = HashMap::new();
        result_variants.insert("Ok".to_string(), vec![Type::None(Span::default())]);
        result_variants.insert("Err".to_string(), vec![Type::Primitive(crate::ast::PrimitiveType::String, Span::default())]);
        globals.insert("Result".to_string(), SymbolKind::Enum { variants: result_variants });

        globals.insert(
            "Ok".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![Type::None(Span::default())],
                return_type: Type::Generic("Result".to_string(), vec![], Span::default()),
            },
        );
        globals.insert(
            "Err".to_string(),
            SymbolKind::Function {
                is_async: false,
                params: vec![Type::Primitive(crate::ast::PrimitiveType::String, Span::default())],
                return_type: Type::Generic("Result".to_string(), vec![], Span::default()),
            },
        );

        Self {
            filename,
            source,
            scopes: Vec::new(),
            globals,
            builtins,
        }
    }

    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn exit_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn declare_local(&mut self, name: String, kind: SymbolKind, span: Span) -> Result<(), Diagnostic> {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&name) {
                return Err(Diagnostic::new(
                    ErrorCode::E0104,
                    format!("Duplicate declaration of `{}` in local scope", name),
                    &self.filename,
                    format!("A variable or parameter named `{}` was already declared in this scope context.", name),
                    "Choose a unique name or rename one of the declarations to resolve the naming conflict.",
                ).with_label(span, "redeclared symbol here", true));
            }
            scope.insert(name, kind);
        } else {
            // No local scope, declare globally
            if self.globals.contains_key(&name) {
                return Err(Diagnostic::new(
                    ErrorCode::E0104,
                    format!("Duplicate declaration of global symbol `{}`", name),
                    &self.filename,
                    format!("A top-level item or function named `{}` already exists in this module namespace.", name),
                    "Ensure names are unique across all functions, structs, enums, and actors in the file.",
                ).with_label(span, "redeclared global here", true));
            }
            self.globals.insert(name, kind);
        }
        Ok(())
    }

    pub fn resolve(&self, name: &str, span: Span) -> Result<SymbolKind, Diagnostic> {
        // 1. Search local scope stack from inner to outer
        for scope in self.scopes.iter().rev() {
            if let Some(kind) = scope.get(name) {
                return Ok(kind.clone());
            }
        }
        // 2. Search globals
        if let Some(kind) = self.globals.get(name) {
            return Ok(kind.clone());
        }
        // 3. Search builtins
        if self.builtins.contains(name) {
            return Ok(SymbolKind::Variable {
                is_mut: false,
                ty: Type::Custom(name.to_string(), span),
            });
        }

        // Return error E0104 Identifier Not Found
        Err(Diagnostic::new(
            ErrorCode::E0104,
            format!("Cannot find identifier `{}` in this scope", name),
            &self.filename,
            format!("The compiler searched local variables, parameter bindings, functions, structs, and actors, but couldn't locate `{}`.", name),
            "Double-check your spelling, ensure the variable is declared, or verify that module imports are resolved.",
        ).with_label(span, "not found in this scope", true))
    }

    pub fn collect_globals(&mut self, prog: &HirProgram) -> Result<(), Diagnostic> {
        for item in &prog.items {
            match item {
                HirItem::Fn(func) => {
                    let mut param_types = Vec::new();
                    for p in &func.params {
                        param_types.push(p.ty.clone());
                    }
                    self.declare_local(
                        func.name.clone(),
                        SymbolKind::Function {
                            is_async: func.is_async,
                            params: param_types,
                            return_type: func.return_type.clone(),
                        },
                        func.span,
                    )?;
                }
                HirItem::Struct { name, fields, span, .. } => {
                    let mut field_map = HashMap::new();
                    for f in fields {
                        field_map.insert(f.name.clone(), f.ty.clone());
                    }
                    self.declare_local(name.clone(), SymbolKind::Struct { fields: field_map }, *span)?;
                }
                HirItem::Enum { name, variants, span, .. } => {
                    let mut variant_map = HashMap::new();
                    for v in variants {
                        variant_map.insert(v.name.clone(), v.types.clone());
                    }
                    self.declare_local(name.clone(), SymbolKind::Enum { variants: variant_map }, *span)?;
                }
                HirItem::Actor { name, fields, methods, span, .. } => {
                    let mut field_map = HashMap::new();
                    for f in fields {
                        field_map.insert(f.name.clone(), f.ty.clone());
                    }
                    let mut method_map = HashMap::new();
                    for m in methods {
                        let mut param_types = Vec::new();
                        for p in &m.params {
                            param_types.push(p.ty.clone());
                        }
                        method_map.insert(m.name.clone(), (param_types, m.return_type.clone(), m.is_async));
                    }
                    self.declare_local(
                        name.clone(),
                        SymbolKind::Actor { fields: field_map, methods: method_map },
                        *span,
                    )?;
                }
                HirItem::Import(path, alias, span) => {
                    let name = alias.clone().unwrap_or_else(|| {
                        path.last().cloned().unwrap_or_default()
                    });
                    self.declare_local(
                        name,
                        SymbolKind::Variable { is_mut: false, ty: Type::Custom("Module".to_string(), *span) },
                        *span,
                    )?;
                }
            }
        }
        Ok(())
    }
}
