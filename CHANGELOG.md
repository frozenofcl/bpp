# Changelog

All notable changes to the B++ programming language project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.3.0] - 2026-07-14

### Added
- **Mid-Level IR (MIR) representation**: Structures in `src/mir.rs` representing Basic Blocks, Statement Assignments, and Jump/Branch Terminators.
- **HIR-to-MIR translation pass**: SSA translation in `src/mir_lower.rs` flattening expressions and loops into basic blocks.
- **`bpp mir` command**: CLI visualization subcommand in `src/main.rs` printing the formatted CFG for user code.
- **Automated MIR tests**: Unit test checking valid SSA generation.

## [0.2.0] - 2026-07-14

### Added
- **High-Level IR (HIR) compilation target**: Added desugared tree structures in `src/hir.rs` mapping type annotations.
- **Intent-First Query Desugaring**: Translator in `src/lowering.rs` lowering query statements to standard library closures.
- **Lexical Symbol Scoping**: Resolver in `src/resolver.rs` checking identifier definitions, nesting, and pre-registering standard collections.
- **Semantic Type Checker**: Bidirectional inference type validation in `src/typecheck.rs` enforcing pattern exhaustiveness, constructor parameters matching, and self-receiver mapping.

## [0.1.0] - 2026-07-14

### Added
- **EBNF Grammar Definition**: Formally defines B++ syntax layout in `docs/grammar.ebnf`.
- **Lexical Analyzer**: Hand-written token scanner in `src/lexer.rs` supporting UTF-8 coordinates and numbers.
- **Recursive Descent Pratt Parser**: Core parser implementation in `src/parser.rs` mapping syntax to AST nodes.
- **Diagnostics System**: Custom mentoring error outputs printed with inline code diff suggestions in `src/error.rs`.
- **Command Line Driver**: Exposes `bpp new`, `bpp ast`, and `bpp run` / `bpp build` syntax validation in `src/main.rs`.
- **Verification Suite**: Created representative test scripts under `examples/` verifying query, safety, async, and error handling syntax.
- **Standard Library Interfaces**: Initial API signatures for `io`, `math`, `fs`, `json`, and `http` modules.
- **RFC Framework**: Initial RFC design proposals created inside `rfcs/`.
