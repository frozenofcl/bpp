# B++ Language Specification (Official Standard v0.1)

---

## 1. Introduction
B++ is a statically typed, memory-safe systems programming language that prioritizes developer intent over implementation details. This document defines the formal language specification, covering the lexical structure, type system, memory layout, concurrency mechanics, module rules, and diagnostics guidelines.

---

## 2. Lexical Structure & Tokens

### 2.1 Character Set
B++ source files are sequence streams of UTF-8 encoded Unicode scalar values.

### 2.2 Identifiers
Identifiers are defined by the regular expression:
`[a-zA-Z_][a-zA-Z0-9_]*`
They are case-sensitive. Identifiers starting with a double underscore `__` are reserved for internal compiler intrinsics.

### 2.3 Keywords
Keywords are reserved and cannot be used as identifiers:
- **Declarations**: `let`, `mut`, `fn`, `struct`, `enum`, `interface`, `impl`, `actor`, `import`, `export`, `as`
- **Control Flow**: `if`, `else`, `match`, `while`, `loop`, `for`, `in`, `return`, `break`, `continue`
- **Error Handling**: `try`, `catch`
- **Intent-First Queries**: `sort`, `find`, `remove`, `update`, `where`, `set`, `by`, `asc`, `desc`, `all`
- **Concurrency & Constants**: `async`, `await`, `nil`, `inout`, `true`, `false`

### 2.4 Literals
- **Integer Literals**: Default to `int64` (`int`). Supports binary (`0b`), octal (`0o`), hexadecimal (`0x`), and digit separating underscores (`1_000_000`).
- **Float Literals**: Default to `float64` (`float`). Formatted as `[0-9]+.[0-9]+(e[+-]?[0-9]+)?`.
- **String Literals**: Enclosed in double quotes `"..."` supporting UTF-8 content and string interpolation via `{expression}` blocks.
- **Char Literals**: Enclosed in single quotes `'...'` representing a single Unicode scalar code point.

---

## 3. Visibility and Module System

### 3.1 File Modules
Every B++ source file acts as a module. Module paths match the file directory structure relative to the project package root.
For example, `src/network/tcp.bpp` maps to module path `network.tcp`.

### 3.2 Visibility Rules
By default, all declarations (types, structs, fields, functions, variables, methods) are **private** (internal) to the enclosing module file.
- The `export` keyword makes a declaration **public** (visible to importing modules).
- Public struct fields must be explicitly marked `export` within the struct declaration to be accessible from outside modules.

```b++
// file: math_helper.bpp
export const PI = 3.14159 // Public const
fn calculate_area(r: float) -> float { ... } // Private helper
```

### 3.3 Module Imports
Modules are loaded using the `import` keyword:
```b++
import math_helper
import math_helper as mh
import math_helper::{PI}
```

---

## 4. Types & Generics

### 4.1 Nominal vs. Structural Typing
- B++ uses **Nominal Typing** for structs and enums. Two structs with identical fields but different names are distinct types.
- B++ uses **Structural Typing** for interfaces. Any nominal struct that implements the method signatures of an interface implicitly implements that interface, eliminating implementation boilerplate.

### 4.2 Generics
Generics use square brackets `[]` to declare type parameters:
```b++
struct List[T] {
    data: [T],
}

fn map[T, U](list: List[T], transform: fn(T) -> U) -> List[U] { ... }
```

---

## 5. Memory Model: Value Ownership Semantics

B++ guarantees memory safety and native speed without a Garbage Collector (GC) by enforcing value ownership:

### 5.1 Value Ownership Rules
1. **Unique Ownership**: Every value has a single owner variable. When the owner variable goes out of scope, the value is deallocated.
2. **Value Copy Semantics**: Assigning a variable to another (e.g. `let mut b = a`) performs a value copy by default. For complex data types (strings, slices, lists), this copy is optimized using **Copy-on-Write (CoW)**.
3. **Reference Sharing via `shared[T]`**: If multiple variables must access the same underlying value, the value is wrapped in `shared[T]`, which is an atomic, reference-counted pointer.

### 5.2 Parameter Mutation (`inout`)
- Parameters are passed as immutable borrows by default.
- If a function needs to mutate a caller's value in-place, the parameter must be marked `inout`, and the caller must explicitly pass it using the `mut` prefix:
```b++
fn reset(mut x: inout int) {
    x = 0
}

let mut score = 100
reset(mut score) // score is now 0
```

---

## 6. Error Handling

B++ does not support runtime exceptions. Errors are handled exhaustively using `Option[T]` and `Result[T, E]`.

### 6.1 Suffix Try Operator (`?`)
The `?` operator evaluates a `Result` or `Option` expression:
- If `Ok(val)` or `Some(val)`, it extracts `val`.
- If `Err(err)` or `None`, it immediately returns the error/none variant from the enclosing function.

### 6.2 Catch Block Operator (`catch`)
For inline error recoveries, `catch` evaluates an expression:
```b++
let db_port = get_env("DB_PORT") catch { 5432 }
```
You can also bind the error to a variable block:
```b++
let conn = connect_db() catch err {
    println("Failed: {err}")
    fallback_connection()
}
```

---

## 7. Concurrency Model

Concurrency in B++ is structured and safe by default, prohibiting shared mutable state across threads.

### 7.1 Async/Await
Asynchronous computations are represented as tasks running on a multi-threaded work-stealing executor. They are defined with `async fn` and driven via `.await`.

### 7.2 Actors
Actors isolate mutable state.
- All actor fields are private and mutable only by the actor itself.
- All exported actor methods are implicitly asynchronous. Method invocations are converted to messages queued in the actor's mailbox and executed sequentially on a single thread context, preventing race conditions without manual locking.

```b++
actor Database {
    mut connection: string

    export fn write(mut self, query: string) {
        // Sequentially processed
    }
}
```

---

## 8. Attributes & Meta Annotations

B++ supports meta-programming and compiler controls via **Attributes** prefixed with `@`:
```b++
@inline
fn fast_math(a: int) -> int { ... }

@test
fn verify_computation() { ... }
```
Attributes can target functions, structs, actors, or imports to guide codegen or configuration.
