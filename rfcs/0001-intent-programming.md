# RFC 0001: Intent-First Programming Desugaring

- **Status**: Proposed
- **Author**: Antigravity & Pair-programmer
- **Date**: 2026-07-14

---

## 1. Summary
Design B++'s **Intent-First** syntactic query structures (`sort`, `find`, `remove`, `update`) as **syntactic sugar** built on top of standard library collections traits and closures. These expressions will be resolved and desugared into core method calls in the **HIR (High-Level Intermediate Representation)** pass, leaving later compiler stages (type checking, optimization, codegen) clean and consistent.

---

## 2. Motivation
B++ aims to combine developer readability with a simple, maintainable compiler implementation (Rule 2: One obvious way; Rule 3: Readable beats clever). Direct execution or compilation of query syntax in LLVM is complex and prone to compiler bugs. Desugaring query expressions into standard closure-based method calls:
- Significantly simplifies the compiler architecture.
- Allows user-defined collections to benefit from B++'s elegant query keywords.
- Ensures consistency between standard loops and query syntax under the hood.

---

## 3. Detailed Design

The desugaring pass runs on the AST before Type Checking. It converts query nodes into method call nodes with closure parameters.

### 3.1 The `sort` statement
**Source Syntax**:
```b++
sort users by age desc
```
**AST Representation**:
`Stmt::Sort { collection: users, by_field: Some("age"), descending: true }`

**HIR Desugared Output**:
```b++
users.sort_by(|a, b| b.age.compare(a.age))
```

---

### 3.2 The `find` expression
**Source Syntax**:
```b++
let adult = find user in users where user.age >= 18
```
**AST Representation**:
`Expr::Find { all: false, var_name: "user", collection: users, condition: (user.age >= 18) }`

**HIR Desugared Output**:
```b++
let adult = users.filter(|user| user.age >= 18).first()
```

For `find all`:
```b++
let active_users = find all u in users where u.is_active
// Desugars to:
let active_users = users.filter(|u| u.is_active)
```

---

### 3.3 The `remove` statement
**Source Syntax**:
```b++
remove users where user.age < 18
```
**AST Representation**:
`Stmt::Remove { collection: users, var_name: "user", condition: (user.age < 18) }`

**HIR Desugared Output**:
```b++
users.remove_by(|user| user.age < 18)
```

---

### 3.4 The `update` statement
**Source Syntax**:
```b++
update users where user.is_active == false set email = "deactivated"
```
**AST Representation**:
`Stmt::Update { collection: users, var_name: "user", condition: (user.is_active == false), assignments: [("email", "deactivated")] }`

**HIR Desugared Output**:
```b++
users.update_by(|user| user.is_active == false, |mut user| {
    user.email = "deactivated"
})
```

---

## 4. Drawbacks & Alternatives
- **Drawback**: Desugared diagnostics might trace back to generated method calls.
- **Resolution**: The compiler's error reporter uses source `Span` tracking to ensure error diagnostics highlight the user's original query source lines, not the desugared HIR code.
