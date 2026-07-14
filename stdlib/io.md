# B++ Standard Library — `io`

The `io` module provides text formatting, console output, and input reading APIs.

---

## 1. Console Output

### 1.1 `print`
Prints a formatted string to standard output (`stdout`).
```b++
export fn print(format: string, args: ...)
```
* **Parameters**:
  - `format`: The target UTF-8 string, supporting interpolation brackets `{}`.
  - `args`: Variadic arguments to print.

### 1.2 `println`
Prints a formatted string followed by a newline character to standard output (`stdout`).
```b++
export fn println(format: string, args: ...)
```

---

## 2. Console Input

### 2.1 `readln`
Reads a single line of input from standard input (`stdin`) until a newline is encountered. Returns the line excluding the newline character.
```b++
export fn readln() -> Result[string, string]
```
* **Returns**:
  - `Ok(string)`: The read input line.
  - `Err(string)`: Error message if the operation failed.
