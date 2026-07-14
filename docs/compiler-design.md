# B++ Compiler Architecture & Pipeline Design

This document specifies the architectural phases and compiler pipeline of the B++ compiler implementation in Rust.

---

## 1. The Compiler Pipeline

To compile high-performance native code safely, B++ uses a multi-layered compilation pipeline consisting of translation, desugaring, analysis, optimization, and code generation passes.

```
                  Source Code (.bpp)
                          │  [Lexer]
                          ▼
                    Token Stream
                          │  [Parser]
                          ▼
                 AST (Syntax Tree)
                          │  [Name Resolution & Desugaring]
                          ▼
            HIR (High-Level IR - Desugared)
                          │  [Type Checker]
                          ▼
               HIR (Fully Typed IR)
                          │  [Control Flow Graph lowering]
                          ▼
              MIR (Mid-Level IR - SSA CFG)
                          │  [Borrow & Lifetime Analysis]
                          ▼
             MIR (Validated & Optimized)
                          │  [LLVM Code Generation]
                          ▼
                       LLVM IR
                          │  [LLVM Optimizer & llc]
                          ▼
                  Native Executable
```

---

## 2. Compilation Phases

### 2.1 Lexical & Syntactic Analysis (Lexer & Parser)
- **Input**: Source file string stream.
- **Output**: Concrete AST (defined in `src/ast.rs`).
- **Functionality**: Performs scanner tokenization and recursive-descent parsing. Tracks `Span` mappings for diagnostics.

### 2.2 Name Resolution & Desugaring (AST → HIR)
- **Input**: AST.
- **Output**: High-Level Intermediate Representation (HIR).
- **Lowering Passes**:
  - Checks scope bindings, resolves imports, and checks identifier definitions.
  - **Intent-First Desugaring**: Lower high-level query expressions into standard library methods. This keeps later stages clean.
    - `sort users by age desc` lowers to `users.sort_by(|a, b| b.age.compare(a.age))`.
    - `find user in users where user.id == 10` lowers to `users.filter(|user| user.id == 10).first()`.
    - `remove users where user.age < 18` lowers to `users.remove_by(|user| user.age < 18)`.
    - `update users where user.active set email = "x"` lowers to `users.update_by(|user| user.active, |mut user| user.email = "x")`.

### 2.3 Type Checking (HIR → Typed HIR)
- **Input**: HIR.
- **Output**: Typed HIR (where every expression is annotated with its resolved concrete Type).
- **Functionality**: Performs bidirectional type inference, validates function parameter compatibility, checks pattern match exhaustiveness, and verifies interface compliance.

### 2.4 Control Flow Graph (CFG) Construction (Typed HIR → MIR)
- **Input**: Typed HIR.
- **Output**: Mid-Level Intermediate Representation (MIR) formatted as a Control Flow Graph (CFG).
- **MIR Structure**:
  - A program in MIR is composed of a list of **Basic Blocks**.
  - A Basic Block consists of a sequential list of **Statements** and ends with a unique **Terminator** (e.g. `Goto`, `SwitchInt`, `Return`, `Panic`).
  - Values are represented using Static Single Assignment (SSA) form using compiler-generated temporaries (`_1`, `_2`, etc.).

```
Basic Block 0 (BB0)
  _1 = arg0 (users)
  _2 = const 18
  goto BB1

Basic Block 1 (BB1)
  _3 = _1.age
  _4 = LessThan(_3, _2)
  SwitchInt(_4) -> [true: BB2, false: BB3]
```

### 2.5 Borrow and Value Analysis (MIR)
- **Input**: MIR.
- **Output**: Validated MIR.
- **Functionality**:
  - Enforces the memory ownership safety rules on the CFG.
  - Tracks value moves, mutations of `inout` parameters, and checks for data access hazards.
  - Inserts compile-time allocations and implicit deallocations (value drops) at block exit scopes.

### 2.6 Code Generation (MIR → LLVM IR)
- **Input**: Validated MIR.
- **Output**: LLVM IR Assembly text (or binary bitcode).
- **Functionality**: Translates Basic Blocks and SSA temporaries into LLVM instructions (`alloca`, `load`, `store`, `br`, `call`, etc.).

### 2.7 Native Compilation (LLVM IR → Executable)
- **Input**: LLVM IR.
- **Output**: Native binary executable (ELF/PE/Mach-O).
- **Functionality**: Feeds IR into the LLVM compilation driver (e.g. via `clang`) to compile optimized machine instructions.
