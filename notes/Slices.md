# Slices
- "*A Reference to a **contiguous part** of a collection*"
- Part of [[Primitive Data Types|Data Types]] | it is a reference, so **no ownership**, see [[References & Borrowing]]

| Slice of | Type |
|---|---|
| [[Strings]] | `&str` |
| Array `[i32; N]` | `&[i32]` |
| [[Vectors]] | `&[T]` |

## String Slices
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

- **\*** Indices are **bytes**, cutting inside a multibyte character -> *panic*
- String literals are already slices: `let s = "Hello";` is a `&str`

## Array Slices
```rust
let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];            // type &[i32]
assert_eq!(slice, &[2, 3]);
```

## Why they are useful
- Returning an **index** is not tied to the data, it can go stale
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
- `as_bytes` -> byte array | `iter` -> each element | `enumerate` -> (index, &element)
- The result **borrows** from `s`, so the compiler protects it
```rust
// let mut s = String::from("hello world");
// let word = first_word(&s);
// s.clear();                 // error[E0502]
// println!("{word}");
```

## Prefer &str for Parameters
- `&str` accepts *both*, `&String` doesn't accept literals
```rust
fn show(s: &str) { println!("{s}"); }

fn main() {
    let owned = String::from("hello world");
    show(&owned[0..5]);   // part of a String
    show(&owned);         // &String works (Deref Coercion, see [[Smart Pointers]])
    show("literal");      // already a slice
}
```
