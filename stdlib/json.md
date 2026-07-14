# B++ Standard Library — `json`

The `json` module provides high-speed JSON parsing, generation, and validation.

---

## 1. Types

### 1.1 `Value`
An enum representing all standard JSON variants:
```b++
export enum Value {
    Null,
    Bool(bool),
    Number(float),
    String(string),
    Array([Value]),
    Object(Map[string, Value]),
}
```

---

## 2. API Functions

### 2.1 `parse`
Parses a JSON string and returns a generic `Value` enum.
```b++
export fn parse(json_str: string) -> Result[Value, string]
```

### 2.2 `stringify`
Serializes a JSON `Value` into its string representation.
```b++
export fn stringify(value: Value) -> string
```

### 2.3 `stringify_pretty`
Serializes a JSON `Value` into a formatted, human-readable string.
```b++
export fn stringify_pretty(value: Value, indent_spaces: int) -> string
```
 exemption block:
```b++
let raw_json = `{"port": 8080}`
let val = json.parse(raw_json)?
```
