# RFC 0002: B++ Module System & Visibility

- **Status**: Proposed
- **Author**: Antigravity & Pair-programmer
- **Date**: 2026-07-14

---

## 1. Summary
This RFC defines the module structure and private-by-default visibility semantics of the B++ language. The module hierarchy maps directly to the file system path structure, and access control is enforced via the `export` keyword.

---

## 2. Motivation
B++ requires a clean and simple structure for code partitioning that avoids cyclic declaration dependencies, namespace pollution, and complex directory headers.
- **Consistency**: Keep the namespace mapping predictable for both humans and AI models (Rule 8: Tooling is part of the language).
- **Security & Safety**: Prevent accidental exposure of internal helper functions and state mutations by defaulting to strict privacy boundaries.

---

## 3. Detailed Design

### 3.1 File Modules
Every `.bpp` file represents a single compilation module. There is no `mod` keyword in B++ to define nested inline modules within a single file. Nested namespaces are achieved exclusively by organizing files in directories.

For a package named `auth`:
- `src/main.bpp` -> entry module.
- `src/utils.bpp` -> module `utils`.
- `src/db/connection.bpp` -> module `db.connection`.

### 3.2 Private-by-Default Visibility
All module declarations (variables, constants, functions, structs, enums, actors, interfaces, and methods) are private to the file in which they are declared. They cannot be referenced by external files importing that module unless prefixed with `export`.

Public struct fields must be marked `export` individually:
```b++
export struct User {
    export id: int,     // Public field
    name: string,       // Private to the file containing User struct
}
```

### 3.3 Import Paths
Modules are imported using `import` statements at the beginning of the file.
```b++
import db.connection
import db.connection as db_conn
import db.connection::{connect, disconnect}
```
Import paths are always resolved relative to the package root directory containing `bpackage.toml` (under package management). Circular imports (e.g. `A` imports `B`, `B` imports `A`) are resolved during the compiler Name Resolution phase. If cyclic type dependencies occur, the compiler emits a friendly mentoring error diagnostic explaining the hazard and suggesting a structural interface refactoring.
