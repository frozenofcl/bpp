# RFC 0003: Exhaustive Pattern Matching

- **Status**: Proposed
- **Author**: Antigravity & Pair-programmer
- **Date**: 2026-07-14

---

## 1. Summary
Exhaustive pattern matching is B++'s core mechanism for control flow dispatch based on sum type structures. It enforces compilation-time verification that every code branch has been addressed.

---

## 2. Motivation
B++ rejects runtime exceptions and null pointer panics. By combining sum types (Algebraic Data Types) like `Option[T]` and `Result[T, E]` with exhaustive compiler checks, we guarantee that error conditions are explicitly handled.
- **Safety**: Eliminate unhandled variants or unaddressed states (Rule 4: Performance should not require unsafe code).
- **Readability**: Replace nested, complex `if-else` blocks with clean structural match branches.

---

## 3. Detailed Design

### 3.1 Match Syntax
A `match` is an expression that yields a value. Every pattern matches against variants and binds nested variables:
```b++
let state = NetworkState.Online("api.bpp-lang.org")

let message = match state {
    NetworkState.Offline => "Disconnected",
    NetworkState.Connecting => "Connecting...",
    NetworkState.Online(server) => "Connected to {server}",
}
```

### 3.2 Wildcard Matcher (`_`)
If a developer does not want to check all variants nominal values, they can catch remaining cases using the wildcard pattern `_`:
```b++
match code {
    200 => println("OK"),
    _ => println("Unhandled code"),
}
```

### 3.3 Exhaustiveness Checking
The compiler's semantic type checker validates that the set of patterns covers the entire domain of the matched type:
- When matching against an `enum` (sum type), every enum variant must have a corresponding pattern, or a wildcard `_` must be supplied.
- If a variant is missed, the compiler emits a friendly mentoring warning (Code `E0106`) listing the missing variant and suggesting a dummy pattern handler.
- When matching integers or strings, a wildcard `_` is always required to satisfy exhaustiveness.
