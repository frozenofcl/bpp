# RFC 0004: Generics & Monomorphization

- **Status**: Proposed
- **Author**: Antigravity & Pair-programmer
- **Date**: 2026-07-14

---

## 1. Summary
B++ uses square brackets `[]` for generic type parameterization (e.g. `List[T]`, `Pair[K, V]`). Generics are instantiated at compile time via **monomorphization** to generate optimized, zero-cost machine code definitions for each concrete type combination.

---

## 2. Motivation
- **AI Readiness**: Square brackets `[]` prevent lexical parsing ambiguities associated with angle brackets `<>` (which collide with less-than `<` and greater-than `>` operator tokens). This leads to predictable syntax and high-accuracy parsing for both compilers and AI models (Rule 9: Consistency over familiarity).
- **Performance**: Zero-cost abstractions. Avoid boxing, runtime type checks, or virtual table lookups (Rule 1: No feature unless it solves a real problem).

---

## 3. Detailed Design

### 3.1 Generic Declarations & Instances
Square brackets parameterize struct, enum, interface, and function definitions:
```b++
struct Array[T] {
    data: [T]
}

fn print_generic[T](value: T) {
    println("{value}")
}
```

### 3.2 Monomorphization Pass
During MIR lowering, B++ performs type substitution (monomorphization) for every unique combination of concrete types used in code:
- If a program instantiates `List[int]` and `List[string]`, the compiler generates two distinct concrete struct layouts in memory:
  - `List_int` (with fields mapped to 64-bit integers).
  - `List_string` (with fields mapped to String structs).
- This results in zero runtime overhead and allows LLVM to perform type-specific optimizations (such as loop unrolling, vectorization, and inlining).

### 3.3 Interface Constraints
Type parameters can be constrained to enforce implementation compliance:
```b++
fn render_item[T: Printable](item: T) {
    item.print()
}
```
If a developer attempts to compile `render_item` with a type that does not satisfy the `Printable` interface, the compiler prints a mentoring diagnostic showing exactly which method signatures are missing from the argument type.
