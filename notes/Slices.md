# Slices
- "*A Reference to a **contiguous part** of a collection*"
- It is a reference, so **no ownership**

## The Problem it solves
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

## String Slices `&str`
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

## first_word with Slices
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

## String Literals
- `let s = "Hello";` -> type is `&str`, a slice pointing into the binary
- That's why literals are immutable

## Prefer `&str` for Parameters
- `&str` accepts *both*, `&String` doesn't accept literals
```rust
fn show(s: &str) { println!("{s}"); }

fn main() {
    let owned = String::from("hello world");
    let literal = "hello world";

    show(&owned[0..5]);   // part of a String
    show(&owned);         // &String works (Deref Coercion, Chapter 15)
    show(literal);        // already a slice
}
```

## Other Slices
```rust
let a = [1, 2, 3, 4, 5];
let slice = &a[1..3];            // type &[i32]
assert_eq!(slice, &[2, 3]);
```
- Works on other collections too -> [[Vectors]]
