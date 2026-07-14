# B++ Compiler Error Registry

This document lists the official compiler error codes (E0001 - E9999) used by the B++ compiler driver.

---

## 1. Syntax & Parser Errors (E0000 - E0099)

### `E0001` — Unexpected Token (Syntax Error)
- **Description**: The parser encountered a token that violates the formal EBNF grammar rules.
- **Example**:
  ```b++
  let x = 10 20
  ```
- **Mentoring Guidance**: Checks for structural errors like missing delimiters or misaligned brackets.

### `E0002` — Unterminated String or Character Literal
- **Description**: A string (`"`) or character (`'`) literal was opened but not closed before the end of the line or file.
- **Example**:
  ```b++
  let msg = "Hello
  ```

### `E0024` — Assignment to Immutable Variable
- **Description**: An attempt was made to reassign a value to an immutable variable.
- **Example**:
  ```b++
  let x = 10
  x = 20
  ```
- **Mentoring Guidance**: Suggests adding the `mut` keyword to the original declaration.

---

## 2. Type System & Semantics Errors (E0100 - E0199)

### `E0101` — Type Mismatch
- **Description**: The resolved type of an expression does not match the expected type.
- **Example**:
  ```b++
  let x: int = "hello"
  ```
- **Mentoring Guidance**: Prints expected vs actual types and points to conversions.

### `E0104` — Identifier Not Found
- **Description**: Referencing a variable, function, actor, or type that is not declared in the current or imported scopes.
- **Example**:
  ```b++
  let y = x + 5 // x is undeclared
  ```

### `E0105` — Visibility Violation
- **Description**: Accessing a private struct field, type, or function from outside its defining module file.
- **Example**:
  ```b++
  import math_helper
  math_helper.private_function()
  ```

---

## 3. Memory & Ownership Errors (E0200 - E0299)

### `E0201` — Use of Moved Value
- **Description**: Referencing a variable whose value ownership has already been transferred (moved).
- **Example**:
  ```b++
  let a = Document()
  let b = a // ownership moves to b
  print_document(a) // error: a used after move
  ```

### `E0202` — Missing call-site Mutability prefix
- **Description**: Passing a variable to an `inout` parameter without writing `mut` at the call site.
- **Example**:
  ```b++
  fn reset(mut x: inout int)
  let mut score = 100
  reset(score) // error: missing 'mut'
  ```

---

## 4. Concurrency Errors (E0300 - E0399)

### `E0301` — Direct Mutation of Actor State
- **Description**: Attempting to mutate an actor's fields directly from outside the actor.
- **Example**:
  ```b++
  let mut db = Database()
  db.connection = "new" // error: direct mutation
  ```

---

## 5. Compiler Internal Errors (E9900 - E9999)

### `E9999` — Internal Compiler Error (ICE)
- **Description**: The compiler encountered an unrecoverable panic or assertion failure.
- **Fix**: File a bug report containing the stack trace.
