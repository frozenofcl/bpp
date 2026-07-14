# B++ Project Development Roadmap

This roadmap defines the core engineering milestones for the B++ compiler and packages ecosystem.

---

## Milestone Releases

### `v0.1` — Syntax Verification (Current)
- [x] Initial EBNF Grammar specification.
- [x] Hand-coded Lexer with character coordinates and Unicode support.
- [x] Recursive-Descent Pratt Parser for statements, generic expressions, and query loops.
- [x] AST representation logic.
- [x] Command Line Driver framework (`bpp new`, `bpp ast`, `bpp run`).
- [x] Mentoring terminal diagnostics with inline diff suggestion formatting.

### `v0.2` — Semantic Analysis & Type Checker (Next)
- [ ] Name Resolution and import scoping validation.
- [ ] Bidirectional type checker (checking parameter types, struct layouts, ADT match exhaustion).
- [ ] Lowering pass converting AST to High-Level IR (HIR) and desugaring Intent-First queries.

### `v0.3` — Mid-Level IR & Code Generation
- [ ] Control Flow Graph (CFG) Construction and MIR translation.
- [ ] SSA temporary mapping.
- [ ] Compile-time borrow checker and lifetime analysis.
- [ ] LLVM IR assembly string generation.
- [ ] Native binary compile verification (linking with `clang`).

### `v0.4` — Standard Library (`stdlib`)
- [ ] Implementation of core package libraries in B++:
  - `io` (Console operations).
  - `math` (Mathematical helpers).
  - `fs` (Filesystem read, write, copy, delete).
  - `json` (Serialization & parsing).
  - `http` (Client/Server actors).

### `v0.5` — Package Manager (`bpkg`)
- [ ] Dependency resolution engine.
- [ ] Local build coordinator and test driver.
- [ ] Shared library registry interface.

### `v1.0` — Stable Release
- [ ] Official reference manuals.
- [ ] Complete IDE integrations (LSP, syntax highlighting).
- [ ] Self-hosting compiler verification.
