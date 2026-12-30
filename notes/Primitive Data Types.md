# Data Types
- "*Rust is **Statically Typed**, every type is known at Compile Time*"
- The compiler *infers* types, annotate when many are possible
```rust
let guess: u32 = "42".parse().expect("Not a number!");
// without ": u32" -> error[E0282]: type annotations needed
```
- **Scalar** (one value) -> Integers, Floats, Booleans, Characters
- **Compound** (grouped) -> Tuples, Arrays
- This note -> the **Primitive** types: scalars, tuples, arrays
- More Data Types -> [[Strings]], [[Slices]], [[Vectors]], [[Structs]]

## Integers
| Bits | Signed | Unsigned |
|---|---|---|
| 8 | `i8` | `u8` |
| 16 | `i16` | `u16` |
| 32 | `i32` | `u32` |
| 64 | `i64` | `u64` |
| 128 | `i128` | `u128` |
| arch | `isize` | `usize` |

- **Range**: signed $-2^{n-1}$ to $2^{n-1}-1$ (Two's Complement) | unsigned $0$ to $2^n-1$
    - `i8` -> -128 to 127 | `u8` -> 0 to 255
- **Default** -> `i32`
- `isize` / `usize` -> 64 or 32 bit, by machine. Used mainly for **indexing**

### Literals
| Form | Example |
|---|---|
| Decimal | `98_222` |
| Hex | `0xff` |
| Octal | `0o77` |
| Binary | `0b1111_0000` |
| Byte (`u8` only) | `b'A'` |

- `_` is only a visual separator | a suffix sets the type: `57u8`

### Integer Overflow
- **Debug build** -> *panic* (program exits with an error)
- **Release build** (`--release`) -> *wraps around*, `u8`: 256 -> 0, 257 -> 1
- **\*** Relying on the wrap is considered an *error*, say what you want instead

| Family | On overflow |
|---|---|
| `wrapping_*` | wraps, in all builds |
| `checked_*` | returns `None` |
| `overflowing_*` | returns (value, `bool`) |
| `saturating_*` | stops at min / max |

```rust
let a: u8 = 250;
a.wrapping_add(10);      // 4
a.checked_add(10);       // None
a.overflowing_add(10);   // (4, true)
a.saturating_add(10);    // 255
```

## Floats
- `f32` (single) and `f64` (double), **IEEE-754**, always signed
- **Default** -> `f64`, about as fast as `f32` on modern CPUs and more precise
```rust
let x = 2.0;         // f64
let y: f32 = 3.0;
```

## Numeric Operations
- `+  -  *  /  %`
- Integer division **truncates toward zero**: `-5 / 3` is `-1`
- **\*** No automatic mixing of types, `1 + 2.0` is an *error*

## Boolean
- `bool` -> `true` / `false`, **1 byte**

## Character
- `char` -> **4 bytes**, a *Unicode Scalar Value*
    - Ranges: `U+0000` to `U+D7FF`, `U+E000` to `U+10FFFF`
- `'single quotes'` for `char`, `"double quotes"` for strings
```rust
let c = 'z';
let z: char = 'ℤ';
let cat = '😻';
```
- **\*** A `char` is not always what a human calls one "character" (see [[Strings#UTF-8 and Indexing]])

## Tuples
- *Fixed length*, types can **differ**
```rust
let tup: (i32, f64, u8) = (500, 6.4, 1);
let (x, y, z) = tup;      // Destructuring
let first = tup.0;        // access by .index
```
- **Unit** `()` -> the empty tuple, means "no value"
    - Expressions that return nothing else return `()`

## Arrays
- *Fixed length*, **same type**, stored on the **Stack**
```rust
let a = [1, 2, 3, 4, 5];
let b: [i32; 5] = [1, 2, 3, 4, 5];   // [type; length]
let c = [3; 5];                       // [value; length] -> [3, 3, 3, 3, 3]
let first = a[0];
```
- Need it to grow or shrink? -> [[Vectors]]. If unsure, use a Vector

### Out of Bounds
- Every index is **checked**, `index >= length` -> *panic*
- A *runtime* index (like user input) compiles fine and panics when run
- A constant one like `a[10]` is caught by the compiler
- Unlike C++ `a[i]`, you never read invalid memory
