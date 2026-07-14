# B++ Compiler Frontend Documentation (Phase 2 - Milestone 1)

This document provides complete technical documentation of the B++ compiler frontend (Lexer, Parser, AST, Mentoring Diagnostics, and CLI driver) implemented in Rust.

---

## 1. Architectural Overview

The compiler frontend compiles B++ source code (`.bpp`) down to an Abstract Syntax Tree (AST), checking for syntactic validity and tracking source spans for precise error reporting.

```
                  Source Code (.bpp)
                          │
                          ▼
            [Lexer] (Character streaming)
                          │
                          ▼
             [Token stream with Spans]
                          │
                          ▼
       [Pratt Parser] (Recursive Descent parsing)
                          │
         ┌────────────────┴────────────────┐
         ▼                                 ▼
   [AST Program]                     [Syntax Errors]
         │                                 │
         ▼                                 ▼
   (Ready for Phase 2.2)         [Mentoring Diagnostics]
                                           │
                                           ▼
                                  Terminal Output & Diffs
```

The compiler is organized as a Cargo project with a library crate (`bpp`) and a binary CLI crate driver (`bpp`):
* **`Cargo.toml`**: Project configuration.
* **`src/lib.rs`**: Main library module declarations.
* **`src/token.rs`**: Token vocabulary and source coordinate tracking.
* **`src/lexer.rs`**: Lexical analyzer.
* **`src/ast.rs`**: AST nodes.
* **`src/parser.rs`**: Hand-coded Pratt and recursive descent parser.
* **`src/error.rs`**: Mentoring compiler diagnostic generator.
* **`src/main.rs`**: Command-line application entry.

---

## 2. Tokens & Source Spans (`src/token.rs`)

### 2.1 Span Tracking (`Span`)
All diagnostics rely on coordinates tracked using the `Span` structure:
```rust
pub struct Span {
    pub start: usize,  // 0-indexed byte offset (inclusive)
    pub end: usize,    // 0-indexed byte offset (exclusive)
    pub line: usize,   // 1-indexed line number
    pub column: usize, // 1-indexed column number
}
```
Spans can be combined using the `Span::merge(self, other)` method to cover full expressions or statements.

### 2.2 Token Kind Vocabulary (`TokenKind`)
Tokens are categorized in the `TokenKind` enum representing:
- **Literals**: Identifiers (`Identifier(String)`), integers (`IntLiteral(i64)`), floats (`FloatLiteral(f64)`), strings (`StringLiteral(String)`), characters (`CharLiteral(char)`), and booleans (`BoolLiteral(bool)`).
- **Declaration Keywords**: `let`, `mut`, `fn`, `struct`, `enum`, `interface`, `impl`, `actor`, `import`, `export`, `as`.
- **Control Flow Keywords**: `if`, `else`, `match`, `while`, `loop`, `for`, `in`, `return`, `break`, `continue`.
- **Error Handling Keywords**: `try`, `catch`.
- **Intent-First Keywords**: `sort`, `find`, `remove`, `update`, `where`, `set`, `by`, `asc`, `desc`, `all`.
- **Concurrency & Constants**: `async`, `await`, `nil`, `inout`, `FatArrow` (`=>`).
- **Operators & Punctuation**: `=`, `+`, `-`, `*`, `/`, `%`, `+=`, `-=`, `*=`, `/=`, `<<`, `>>`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&`, `^`, `|`, `&&`, `||`, `!`, `.`, `?`, `:`, `::`, `,`, `->`, and grouping characters `()`, `{}`, `[]`.

---

## 3. Lexical Analyzer (`src/lexer.rs`)

The `Lexer` is hand-written to process UTF-8 string slices sequentially. It uses a `Peekable<CharIndices>` iterator to scan tokens and track code coordinate transitions.

### 3.1 Lexing Rules
- **Whitespace**: Skipped.
- **Newlines**: Reset columns and increment lines.
- **Comments**: Single-line (`//`) comments are skipped.
- **Identifiers**: Match `[a-zA-Z_][a-zA-Z0-9_]*`. Checked against a keyword lookup table to produce keyword tokens.
- **Numeric Literals**:
  - Binary (`0b1010`), Octal (`0o77`), Hexadecimal (`0x7F`) are parsed into decimal integers.
  - Decimal numbers support underscores (`1_000_000`).
  - Floating point numbers support standard decimal parts (`3.14`) and exponents (`1e-10`).
- **String Literals**: Parse characters between double quotes `"..."` supporting escape sequences (`\n`, `\t`, `\"`, etc.).
- **Char Literals**: Match single characters wrapped in `'...'`.
- **Operators**: Evaluated greedily (e.g. peeking at `>` after `=` generates `TokenKind::FatArrow` instead of an assignment and comparison).

---

## 4. Abstract Syntax Tree (`src/ast.rs`)

B++ structures are represented as structured sum types:

### 4.1 Program structure (`Program` / `Item`)
A B++ file parses into a list of top-level items:
- `Item::Import`: Module imports.
- `Item::Fn`: Standard or `async` function definitions.
- `Item::Struct`: User-defined data fields.
- `Item::Enum`: Sum types with optional payloads (e.g. `Option[T]`, `Result[T, E]`).
- `Item::Actor`: Isolated concurrent state engines enclosing fields and serializing methods.

### 4.2 Statements (`Stmt`)
Statements do not return values (except inside blocks):
- `Stmt::Let`: Local variable bindings (supporting `mut` and type annotations).
- `Stmt::Assign`: Variable assignment (`=`, `+=`, etc.).
- `Stmt::While`, `Stmt::Loop`, `Stmt::For`: Control flow loops.
- `Stmt::Return`, `Stmt::Break`, `Stmt::Continue`: Jump statements.
- **Intent-First Statements**:
  - `Stmt::Sort`: In-place sorting: `sort <collection> by <field> asc|desc`.
  - `Stmt::Remove`: Conditional element pruning: `remove <collection> where <condition>`.
  - `Stmt::Update`: Conditional batch updates: `update <collection> where <condition> set <field> = <val>`.

### 4.3 Expressions (`Expr`)
Expressions return values:
- Primitive Literals: Int, Float, String, Char, Bool, Nil.
- `Expr::Binary` & `Expr::Unary`: Operations.
- `Expr::Block`: Enclosed statements yielding a final expression value.
- `Expr::If` & `Expr::Match`: Match arms and conditional branches (evaluated as expressions).
- `Expr::Call`, `Expr::MemberAccess`, `Expr::Index`: Property/element references.
- `Expr::Try`: Suffix error checking (`expr?`).
- **`Expr::Catch`**: In-place error recovery with optional error variable binding: `expr catch err { ... }`.
- **`Expr::Closure`**: Lambdas E.g., `|mut doc| { ... }`.
- **`Expr::Find`**: Inline item searching (single or `all` matchers): `find all x in list where x.active`.

---

## 5. Pratt & Recursive Descent Parser (`src/parser.rs`)

Parsing is performed using a hand-written recursive descent parser combined with a **Pratt Parser** for binary, unary, and postfix expressions.

### 5.1 Operator Precedence
Precedence rules are configured in the `Precedence` enum:
`None` < `Assignment` < `LogicalOr` < `LogicalAnd` < `BitOr` < `BitXor` < `BitAnd` < `Equality` < `Comparison` < `Shift` < `Term` < `Factor` < `Unary` < `Call`

Assignment operators (`=`, `+=`, etc.) are resolved with `Precedence::None` at the expression level to ensure they are parsed as statement assignments (`Stmt::Assign`) rather than standard binary expressions, which prevents Pratt parsing collisions.

### 5.2 Resolution of Syntactic Ambiguities
B++ supports brace-enclosed struct initializers (`User { id: 1 }`) and brace-enclosed code blocks (`if condition { ... }`). When an identifier is immediately followed by `{`, the parser must distinguish a struct instantiation from a block.

The parser resolves this by cloning the lexer and **peeking two tokens ahead**:
- If the token after `{` is an identifier followed immediately by a colon `:`, the parser resolves the expression as a `Expr::StructInit`.
- Otherwise, it treats it as an identifier followed by a block (e.g. a loop structure or conditional statement).

```rust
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
```

---

## 6. Mentoring Diagnostics (`src/error.rs`)

In alignment with B++'s design rules (Rules 5 and 6: the compiler is a mentor), compiler errors are printed in a structured format:

1. **Header**: Unique Error Code (e.g. `Error[E0001]`) and error summary.
2. **Context Line Indicator**: Full path to file, line number, and column.
3. **Highlighted Source Code Block**: Line numbers and the exact source code lines. Underneath the offending text, custom markers are rendered:
   - `^^^^` (Primary underline indicating the exact location of the error).
   - `----` (Secondary underline pointing to related elements like definitions).
4. **Why this happened**: A human-readable paragraph explaining why the syntax is wrong and clarifying the underlying language concept.
5. **How to fix it**: Step-by-step guidance to resolve the problem.
6. **Suggested Code Diff**: Visual side-by-side `-` and `+` diff detailing the exact change needed.

### 6.1 Example Output
```text
Error[E0024]: Cannot assign to immutable variable `count`
  --> src/main.bpp:4:5
   |
 3 |     let count = 10
   |         ----- variable defined here as immutable
 4 |     count = 20
   |     ^^^^^^^^^^ cannot assign to immutable variable
   |

Why this happened:
  In B++, variables declared with `let` are immutable by default to prevent accidental side effects. 
  If you want to modify a variable's value later, you must declare it with `let mut`.

How to fix it:
  Add the `mut` keyword to the variable declaration.

Suggested code change:
  --> src/main.bpp:3:9
   |
 3 | -   let count = 10
 3 | +   let mut count = 10
   |
```

---

## 7. Command Line Interface Usage (`src/main.rs`)

The compiler executable toolchain provides commands for driving compilation:

### 7.1 Create a new project
```bash
bpp new <project_name>
```
Generates a skeleton B++ directory structure:
- `<project_name>/src/main.bpp`
- `<project_name>/README.md`

### 7.2 Run parser validation
```bash
bpp run <file.bpp>
```
Validates the syntax of a B++ source file and executes a mock run. If any syntax error is present, a pretty diagnostic layout is printed to the standard error stream.

### 7.3 Build program
```bash
bpp build <file.bpp>
```
Validates syntax and prepares native compilation (currently validates syntax).

### 7.4 Print AST Debug representation
```bash
bpp ast <file.bpp>
```
Parses the file and dumps a readable formatted Rust debug printout of the Abstract Syntax Tree.
