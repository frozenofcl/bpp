# B++ Language Specification (Phase 1)

This document serves as the formal specification for **B++**, a modern systems programming language designed for speed, safety, simplicity, and intent-first programming.

---

## 1. Lexical Grammar

### 1.1 Source Encoding
B++ source files must be encoded in UTF-8. The standard file extension is `.bpp`.

### 1.2 Whitespace and Newlines
Whitespace (spaces, tabs) is used to separate tokens. B++ is **not** indentation-sensitive for blocks; blocks are defined using curly braces `{}`. However, clean indentation is enforced by the compiler's formatter (`bpp fmt`). Newlines function as statement terminators in most cases, making semicolons `;` optional except when separating multiple statements on a single line.

### 1.3 Comments
B++ supports two types of comments:
* **Line Comments**: Start with `//` and extend to the end of the line.
* **Documentation Comments**: Start with `///` and are parsed by the compiler to generate documentation (`bpp doc`). They support Markdown.

```b++
// This is a line comment.

/// Represents a 2D coordinate.
struct Point {
    x: int,
    y: int,
}
```

### 1.4 Identifiers
Identifiers are case-sensitive. They must start with an ASCII letter (`a-z`, `A-Z`) or an underscore `_`, followed by letters, digits (`0-9`), or underscores.
* Valid: `user_name`, `Point2D`, `_internal`, `count1`
* Invalid: `1count`, `user-name`, `class` (keyword)

### 1.5 Literals
* **Integer**: Decimal (`123`), Hexadecimal (`0x7F`), Binary (`0b1010`), Octal (`0o77`). Supports underscores for readability (`1_000_000`).
* **Float**: Decimal with a fractional part (`3.14159`), optionally with an exponent (`1e-10`).
* **String**: UTF-8 character sequences enclosed in double quotes (`"Hello, B++"`). Supports standard escape characters (`\n`, `\t`, `\"`, `\\`, etc.) and string interpolation.
* **Raw String**: Enclosed in backticks (`` `raw string \ no escape` ``).
* **Char**: A single Unicode code point enclosed in single quotes (`'a'`, `'π'`, `'\n'`).
* **Boolean**: `true` or `false`.

```b++
let count = 1_000_000
let pi = 3.14159
let greeting = "Hello, user {id}!" // String interpolation
let path = `C:\Program Files\App`    // Raw string
let symbol = 'λ'
```

---

## 2. Keywords and Operators

### 2.1 Reserved Keywords
Keywords are reserved and cannot be used as identifiers.

| Category | Keywords |
| :--- | :--- |
| **Declarations** | `let`, `mut`, `fn`, `struct`, `enum`, `interface`, `impl`, `actor`, `import`, `export`, `as` |
| **Control Flow** | `if`, `else`, `match`, `while`, `loop`, `for`, `in`, `return`, `break`, `continue` |
| **Error Handling** | `try`, `catch` |
| **Intent-First** | `sort`, `find`, `remove`, `update`, `where`, `set`, `by`, `asc`, `desc`, `all` |
| **Concurrency** | `async`, `await` |
| **Constants** | `true`, `false`, `nil` |

### 2.2 Operator Precedence and Associativity
Operators are evaluated in the following order of precedence (highest to lowest):

| Precedence | Operator | Description | Associativity |
| :--- | :--- | :--- | :--- |
| 1 (Highest) | `.` `?` `[]` `()` | Member access, Try, Indexing, Call | Left-to-Right |
| 2 | `-` `!` | Unary minus, Logical NOT | Right-to-Left |
| 3 | `*` `/` `%` | Multiplication, Division, Remainder | Left-to-Right |
| 4 | `+` `-` | Addition, Subtraction | Left-to-Right |
| 5 | `<<` `>>` | Bitwise Shifts | Left-to-Right |
| 6 | `<` `<=` `>` `>=` | Relational operators | Left-to-Right |
| 7 | `==` `!=` | Equality operators | Left-to-Right |
| 8 | `&` | Bitwise AND | Left-to-Right |
| 9 | `^` | Bitwise XOR | Left-to-Right |
| 10 | `\|` | Bitwise OR | Left-to-Right |
| 11 | `&&` | Logical AND | Left-to-Right |
| 12 | `\|\|` | Logical OR | Left-to-Right |
| 13 (Lowest) | `=` `+=` `-=` `*=` `/=` | Assignment operators | Right-to-Left |

---

## 3. Type System

B++ is a statically, strongly typed language. Types are fully resolved at compile time.

### 3.1 Primitive Types
* **Integers**:
  - Signed: `int8`, `int16`, `int32`, `int64` (aliased as `int`, which is the default).
  - Unsigned: `uint8` (aliased as `byte`), `uint16`, `uint32`, `uint64` (aliased as `uint`).
  - Architecture-dependent size: `isize`, `usize`.
* **Floats**: `float32`, `float64` (aliased as `float`, which is the default).
* **Booleans**: `bool`.
* **Characters**: `char` (represents a 4-byte UTF-8 Unicode scalar value).
* **Strings**: `string` (an immutable, UTF-8 encoded sequence of bytes).

### 3.2 Compound Types
* **Tuples**: Ordered groupings of values of different types.
  ```b++
  let info: (int, string) = (404, "Not Found")
  let code = info.0
  let msg = info.1
  ```
* **Arrays**: Fixed-size, homogeneous collections of elements stored contiguously in memory.
  ```b++
  let coordinates: [float; 3] = [0.0, 1.5, -3.2]
  ```
* **Slices**: Dynamically-sized views into contiguous sequences (arrays or vectors).
  ```b++
  let slice: [int] = coordinates[0..2]
  ```

### 3.3 Nominal Types
* **Structs**: Product types that bundle named fields.
  ```b++
  struct User {
      id: int,
      name: string,
      mut email: string, // Fields can be marked mutable individually
  }
  ```
* **Enums (Algebraic Data Types)**: Sum types that can hold data in their variants.
  ```b++
  enum NetworkState {
      Offline,
      Connecting,
      Online(string), // Variant with payload
  }
  ```

### 3.4 Generics
B++ supports generic types and functions using square brackets `[]` to avoid visual clutter and parser ambiguity.
```b++
struct Pair[T] {
    first: T,
    second: T,
}

fn swap[T](p: Pair[T]) -> Pair[T] {
    return Pair[T] {
        first: p.second,
        second: p.first,
    }
}
```

### 3.5 Built-In Container Enums
Instead of using `null` pointers, B++ represents optionality and error propagation via standard library enums:
```b++
enum Option[T] {
    Some(T),
    None,
}

enum Result[T, E] {
    Ok(T),
    Err(E),
}
```

---

## 4. Memory Model: Value Ownership Semantics

To achieve high performance and memory safety without a garbage collector or manual memory management, B++ relies on **Value Ownership Semantics** (also known as Mutable Value Semantics).

### 4.1 Value Ownership Rules
1. **Values have a single owner**: Every value has a unique variable that acts as its owner. When the owner goes out of scope, the value is automatically deallocated.
2. **Implicit Copy/Move**:
   - Variables are value types by default. Assigning a value to another variable creates an independent copy.
   - For heavy data structures, the compiler implements **Copy-on-Write (CoW)** optimization under the hood, ensuring copies are cheap.
   - Moving ownership can be enforced or optimized by the compiler for temporary values.
3. **No Unsafe Sharing**: Safe code does not allow raw pointers or arbitrary reference sharing. This eliminates data races and dangling references at compile time.

### 4.2 Parameter Passing
Functions receive parameters using clear semantics:
* **Read-Only Parameters (Default)**: Passed by value conceptually, but optimized as high-performance immutable borrows by the compiler.
* **Mutable In-Out Parameters (`inout`)**: Allows a function to modify the caller's value directly. The argument must be marked with `mut` at the call site.
  ```b++
  fn increment(mut value: inout int) {
      value += 1
  }

  let mut score = 10
  increment(mut score)
  // score is now 11
  ```

### 4.3 Reference Sharing via `shared[T]`
When shared state is strictly necessary (e.g., graph nodes, shared cache), B++ provides a built-in atomic reference-counted smart pointer wrapper: `shared[T]`.
```b++
let data = shared.new(User { id: 1, name: "Alice", email: "alice@example.com" })
let data_clone = data.clone() // Increments reference count
```

---

## 5. Intent-First Syntactic Structures

One of B++'s defining features is its built-in syntactic sugar for high-level intent, which maps directly to clean, compiled loops and operations.

### 5.1 Sorting (`sort`)
Sorting is a first-class intent.
```b++
// Syntax: sort <collection> [by <key>] [asc | desc]
sort users by name asc
sort scores desc
```
Under the hood, this compiles to:
```b++
users.sort_by(|a, b| a.name.compare(b.name))
scores.sort_by(|a, b| b.compare(a))
```

### 5.2 Searching (`find`)
Searching returns an `Option[T]` for single queries, or a slice/vector when searching for multiple items.
```b++
// Find single item
// Syntax: find <var> in <collection> where <condition>
let admin = find user in users where user.id == 1

// Find all items matching condition
// Syntax: find all <var> in <collection> where <condition>
let active_users = find all u in users where u.is_active
```

### 5.3 Removal (`remove`)
Removal mutates the collection in-place.
```b++
// Syntax: remove <collection> where <condition>
remove users where user.age < 18
```

### 5.4 Updating (`update`)
Updating modifies elements matching a condition in-place.
```b++
// Syntax: update <collection> where <condition> set <assignments>
update users where user.is_active == false set email = "inactive", name = "Deactivated"
```

### 5.5 Custom Iterables
Any user-defined collection can support these intent-first operators by implementing the standard library's `Queryable` interface:
```b++
interface Queryable[T] {
    fn filter(self, predicate: fn(T) -> bool) -> Self
    fn sort_by(mut self, comparator: fn(T, T) -> Order)
    fn remove_by(mut self, predicate: fn(T) -> bool)
    fn update_by(mut self, predicate: fn(T) -> bool, transformer: fn(mut T))
}
```

---

## 6. Control Flow

### 6.1 Conditionals (`if` expressions)
`if` statements are expressions and return a value. Both branches must return compatible types when used as an expression.
```b++
let status = if score >= 50 { "Pass" } else { "Fail" }
```

### 6.2 Pattern Matching (`match` expressions)
`match` enables exhaustive, compiler-checked structural matching.
```b++
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

let action = match light {
    TrafficLight.Red => "Stop",
    TrafficLight.Yellow => "Caution",
    TrafficLight.Green => "Go",
}
```

### 6.3 Loops (`while`, `loop`, `for`)
* **While**: Conditional loop.
  ```b++
  while x < 10 {
      x += 1
  }
  ```
* **Loop**: Infinite loop, broken via `break`.
  ```b++
  loop {
      let data = socket.read()
      if data.is_empty() {
          break
      }
      process(data)
  }
  ```
* **For**: Collection iteration.
  ```b++
  for user in users {
      println(user.name)
  }
  ```

---

## 7. Error Handling

B++ rejects runtime exceptions. Errors are representing using the `Result[T, E]` type.

### 7.1 The `?` Propagator Operator
Like Rust, suffixing a `Result`-returning expression with `?` will return the error immediately from the enclosing function if it is an `Err`.
```b++
fn read_config(path: string) -> Result[Config, IOError] {
    let file = open_file(path)? // Propagates IOError
    let content = file.read_string()?
    return Ok(parse_config(content))
}
```

### 7.2 The `catch` Clause
For inline error handling, the `catch` keyword evaluates a fallback block if the expression returns an `Err`. The error is bound to a default variable `err` or a named variable.
```b++
// Simple catch binding to default value
let port = read_port_from_env() catch { 8080 }

// Explicit error binding
let data = fetch_api() catch err {
    println("Failed to fetch API: {err}")
    default_payload()
}
```

---

## 8. Concurrency Model

B++ incorporates safe, high-performance structured concurrency.

### 8.1 Async/Await
Functions can be declared asynchronous with `async` and waited upon using `await`.
```b++
async fn fetch_data() -> string {
    let response = http.get("https://api.bpp-lang.org/v1/status").await?
    return response.body
}
```

### 8.2 Actors
To safely manage shared mutable state between asynchronous tasks without locking errors, B++ supports **Actors** as first-class citizens. Actors isolate their state and handle incoming messages sequentially via async method calls.
```b++
actor Counter {
    mut count: int = 0

    export fn increment(mut self) {
        self.count += 1
    }

    export fn get_count(self) -> int {
        return self.count
    }
}

// Usage
let counter = Counter()
await counter.increment() // Thread-safe, serialized execution
let current = await counter.get_count()
```

---

## 9. Module System

### 9.1 Files and Modules
Every B++ file is a module. The directory structure defines the module hierarchy.

### 9.2 Exports and Imports
By default, declarations in a file are private to that file. The `export` keyword exposes them to other modules.
```b++
// In math_utils.bpp
export const PI = 3.14159

export fn add(a: int, b: int) -> int {
    return a + b
}
```

Importing modules is achieved using the `import` keyword:
```b++
// In main.bpp
import math_utils

fn main() {
    let sum = math_utils.add(5, 10)
    println("Sum: {sum}")
}
```
Or importing specific elements:
```b++
import math_utils::{PI, add}
import math_utils as mu // Alias
```

---

## 10. Compiler Diagnostics & Error Philosophy

The B++ compiler is designed to act as a mentor. All errors printed by `bpp` must follow a strict, human-friendly visual structure.

### 10.1 Diagnostic Format
Every compiler error output consists of:
1. **Error Code and Summary**: A unique, searchable code (e.g., `E0104`) and clear explanation.
2. **Context Code Snippet**: Highlighted source code showing the error line.
3. **Detailed Explanation**: Why the error occurred, not just what it is.
4. **Actionable Fix/Code Suggestion**: Clean copy-pasteable suggestion.

### 10.2 Example Diagnostic Output
If a developer tries to modify a variable not declared as mutable:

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

## 11. Standard Library Core Packages

The B++ standard library contains standard batteries-included packages:

* **`io`**: Text formatting, terminal output/input (`print`, `println`, `readln`).
* **`math`**: Basic mathematical functions, constants, and trigonometry (`sin`, `cos`, `sqrt`, `PI`).
* **`string`**: Rich string manipulation, Unicode conversion, regex matching.
* **`collections`**: Key data structures: `List[T]`, `Map[K, V]`, `Set[T]`.
* **`time`**: Durations, timestamps, calendar date operations.
* **`fs`**: File reading/writing, path resolution, directory traversal.
* **`network`**: TCP/UDP socket communication.
* **`json`**: Native high-speed JSON serialization and deserialization.
* **`http`**: Native HTTP client and simple server implementation.
* **`crypto`**: Standard hashing and encryption functions (`sha256`, `aes`, `bcrypt`).
