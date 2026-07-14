# B++ Standard Library — `fs`

The `fs` module provides synchronous and asynchronous file system operations.

---

## 1. File Metadata

### 1.1 `exists`
Checks if a file or directory exists at the target path.
```b++
export fn exists(path: string) -> bool
```

### 1.2 `is_file`
Returns true if the path points to an existing file.
```b++
export fn is_file(path: string) -> bool
```

### 1.3 `is_dir`
Returns true if the path points to an existing directory.
```b++
export fn is_dir(path: string) -> bool
```

---

## 2. File Operations

### 2.1 `read`
Reads the entire file into a UTF-8 string.
```b++
export fn read(path: string) -> Result[string, string]
```

### 2.2 `write`
Writes string content to a file, replacing its contents. Creates the file if it does not exist.
```b++
export fn write(path: string, content: string) -> Result[nil, string]
```

### 2.3 `append`
Appends content to the end of a file.
```b++
export fn append(path: string, content: string) -> Result[nil, string]
```

### 2.4 `copy`
Copies a file from the source path to the destination path.
```b++
export fn copy(src: string, dest: string) -> Result[nil, string]
```

### 2.5 `move`
Renames or moves a file from the source path to the destination path.
```b++
export fn move(src: string, dest: string) -> Result[nil, string]
```

### 2.6 `delete`
Deletes a file at the target path.
```b++
export fn delete(path: string) -> Result[nil, string]
```
