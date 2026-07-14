# B++ Standard Library — `math`

The `math` module provides standard mathematical constants and functions.

---

## 1. Constants

### 1.1 `PI`
Ratio of a circle's circumference to its diameter.
```b++
export const PI: float = 3.141592653589793
```

### 1.2 `E`
Base of natural logarithms.
```b++
export const E: float = 2.718281828459045
```

---

## 2. Functions

### 2.1 `sin`
Computes the sine of a float (in radians).
```b++
export fn sin(x: float) -> float
```

### 2.2 `cos`
Computes the cosine of a float (in radians).
```b++
export fn cos(x: float) -> float
```

### 2.3 `tan`
Computes the tangent of a float (in radians).
```b++
export fn tan(x: float) -> float
```

### 2.4 `sqrt`
Computes the square root of a float. Returns an error if the argument is negative.
```b++
export fn sqrt(x: float) -> Result[float, string]
```

### 2.5 `pow`
Computes `base` raised to the power of `exponent`.
```b++
export fn pow(base: float, exponent: float) -> float
```

### 2.6 `abs`
Returns the absolute value.
```b++
export fn abs(x: float) -> float
export fn abs_int(x: int) -> int
```
