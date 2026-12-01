# B++ Programming Language

**B++** is a modern systems programming language focused on **speed**, **safety**, **simplicity**, and **intent-first programming**.

---

## Vision Statement

> **B++ is a modern systems programming language that prioritizes developer intent over implementation details. It combines Rust-level performance and safety with syntax that's easy to read, easy to learn, and designed for both humans and AI-assisted development.**

Our goal is not to compete by copying existing languages. Instead, B++ removes unnecessary complexity while maintaining professional-grade performance and reliability.

---

## B++ at a Glance

* **Fast.** Native compilation via LLVM. Zero-cost abstractions.
* **Safe.** Memory-safe. Thread-safe. No undefined behavior in safe code.
* **Simple.** Readable code is a feature. Write what you want, not how.

*Built with Rust. Designed for humans and AI.*

---

## Core Principles

🚀 **Fast like Rust**
- Native compilation via LLVM backend
- Zero-cost abstractions
- Highly optimized execution

🛡 **Safe by Default**
- Memory-safe and thread-safe
- No undefined behavior in safe code
- No manual memory management

📖 **Intent-First Design**
- Code reads almost like English
- Minimize boilerplate and unnecessary syntax
- One obvious way to solve each problem

🤖 **Designed for AI**
- Predictable grammar and consistent syntax
- Machine-friendly structure
- Excellent compiler diagnostics

💬 **Friendly Compiler**
Every error includes:
- What happened
- Why it happened
- How to fix it
- Suggested code

📦 **One Official Toolchain**
No fragmented ecosystem:
- `bpp new` · `bpp build` · `bpp run`
- `bpp fmt` · `bpp lint` · `bpp test`
- `bpp doc` · `bpkg install`

---

## Intent-First Programming

B++ prioritizes developer intent over implementation details.

**Traditional (C++/Rust):**
```cpp
std::sort(users.begin(), users.end());
std::find_if(users.begin(), users.end(), [](const User& u) { return u.id == 10; });
users.erase(std::remove_if(users.begin(), users.end(), [](const User& u) { return u.age < 18; }), users.end());
```

**B++:**
```b++
sort users
find user in users where id == 10
remove users where age < 18
```

---

## Design Rules

1. **No feature unless it solves a real problem.**
2. **One obvious way to do something.**
3. **Readable beats clever.**
4. **Performance without unsafe code.**
5. **Errors teach, not confuse.**
6. **The compiler is your mentor.**
7. **Standard library is batteries-included.**
8. **Tooling is part of the language.**
9. **Consistency over familiarity.**
10. **Code should be understandable six months later.**

---

## Language Architecture

```
Source Code (.bpp) → Lexer → Parser → AST → Semantic Analysis
      ↓
Intermediate Representation (IR) → LLVM → Native Executable
```

---

## Development Roadmap

| Phase | Focus | Status |
|-------|-------|--------|
| **1** | Language Design (keywords, grammar, type system, module system, error handling) | **Current** |
| **2** | Compiler (Lexer, Parser, AST, Semantics, IR, LLVM backend) | Planned |
| **3** | Standard Library (io, math, string, collections, time, fs, network, json, http, crypto) | Planned |
| **4** | Package Manager (bpkg) | Planned |
| **5** | Developer Tools (fmt, lint, test, doc) | Planned |


<hr>

<p align="center">
  <a href="https://frozenn.in">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/frozenofcl/Archive/main/frozen-dark.svg">
      <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/frozenofcl/Archive/main/frozen-light.svg">
      <img alt="Frozen" src="https://raw.githubusercontent.com/frozenofcl/Archive/main/frozen-light.svg">
    </picture>
  </a>
</p>

<hr>
