# Data Types
- "*Rust is **Statically Typed**, every type is known at Compile Time*"
- The compiler *infers* types, annotate when many are possible
```rust
let guess: u32 = "42".parse().expect("Not a number!");
// without ": u32" -> error[E0282]: type annotations needed
```
- **Scalar** (one value) -> Integers, Floats, Booleans, Characters
- **Compound** (grouped) -> Tuples, Arrays
- **Slices** -> a borrowed part of a collection, see [[#Slices]]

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
- **\*** A `char` is not always what a human calls one "character" (see [[Strings]])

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

## Slices
- "*A Reference to a **contiguous part** of a collection*"
- It is a reference, so **no ownership**

### The Problem it solves
```rust
fn first_word(s: &String) -> usize {          // index of end of word
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    s.len()
}
```
- `as_bytes` -> byte array | `iter` -> each element | `enumerate` -> (index, &element)
- `&item` in the pattern takes the value out of the reference
- **\*** The `usize` isn't tied to `s`: after `s.clear()` it is still 5, and *wrong*

### String Slices `&str`
```rust
let s = String::from("hello world");
let hello = &s[0..5];
let world = &s[6..11];
```
- `[start..end]`, `end` is **excluded**
- Stores a *pointer to the start* and a *length* (`end - start`)

| Short | Same as |
|---|---|
| `&s[..2]` | `&s[0..2]` |
| `&s[3..]` | `&s[3..len]` |
| `&s[..]` | `&s[0..len]` |

- **\*** Indices are **bytes**, cutting inside a multibyte UTF-8 character -> *panic*

### first_word with Slices
```rust
fn first_word(s: &str) -> &str {
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}
```
- Now the result is **tied to** the data
```rust
// let mut s = String::from("hello world");
// let word = first_word(&s);
// s.clear();                 // error[E0502]
// println!("{word}");
```
- `clear` needs `&mut`, while `word` still holds a `&`, see [[References & Borrowing#The Rules]]

### String Literals
- `let s = "Hello";` -> type is `&str`, a slice pointing into the binary
- That's why literals are immutable

### Prefer `&str` for Parameters
- `&str` accepts *both*, `&String` doesn't accept literals
```rust
fn show(s: &str) { println!("{s}"); }

fn main() {
    let owned = String::from("hello world");
    let literal = "hello world";

    show(&owned[0..5]);   // part of a String
    show(&owned);         // &String works (Deref Coercion, see [[Smart Pointers]])
    show(literal);        // already a slice
}
```

### Other Slices
```rust
let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];            // type &[i32]
assert_eq!(slice, &[2, 3]);
```
- Works on other collections too (see [[Vectors]])
