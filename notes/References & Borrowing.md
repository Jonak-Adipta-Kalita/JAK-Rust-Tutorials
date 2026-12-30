# References & Borrowing
- "*A **Reference** lets you use a value **without owning it**. Creating one is **Borrowing***"
- Unlike a raw pointer, it is *guaranteed* to point to a valid value

## Immutable Reference
```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("{s1} has length {len}");   // s1 still ours
}

fn calculate_length(s: &String) -> usize {
    s.len()
}   // s goes out of scope, nothing is dropped
```
- `&` -> reference | `*` -> dereference (see [[Smart Pointers]])
- References are **immutable by default**
    - `some_string.push_str(..)` through `&String` -> `error[E0596]`

## Mutable Reference
```rust
fn main() {
    let mut s = String::from("hello");   // 1. variable is mut
    change(&mut s);                      // 2. pass &mut
}

fn change(text: &mut String) {           // 3. accept &mut
    text.push_str(", world");
}
```

## The Rules
- At any time: **either one** `&mut` **or any number** of `&`
- References must **always be valid**

```rust
let mut s = String::from("hello");
let r1 = &mut s;
// let r2 = &mut s;     // error[E0499] if r1 is used later
r1.push('!');
```
```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;            // many readers: fine
// let r3 = &mut s;     // error[E0502] if r1 or r2 is used later
println!("{r1} {r2}");
```

### Where a Reference's Scope Ends
- At its **last use**, not at the closing `}`
```rust
let mut s = String::from("hello");
let r1 = &s;
println!("{r1}");       // last use of r1
let r3 = &mut s;        // fine
r3.push('!');
```
- A new `{ }` block also ends a borrow early
```rust
let mut s = String::from("hello");
{
    let r1 = &mut s;
}                       // r1 gone
let r2 = &mut s;
```

## Why? Data Races
- A **Data Race** needs all three:
    1. Two or more pointers access the same data at the same time
    2. At least one is writing
    3. No synchronisation
- Causes *undefined behaviour*, Rust refuses to compile it

## Dangling References
- "*A reference to memory which is already freed*", not possible in Rust
```rust
// fn dangle() -> &String {        // error[E0106]: missing lifetime specifier
//     let s = String::from("hello");
//     &s                          // s is dropped at }
// }

fn no_dangle() -> String {
    let s = String::from("hello");
    s                              // move it out instead
}
```
- See [[Lifetimes]]

## Which one to take?
| Parameter | Function can | Caller keeps it? |
|---|---|---|
| `String` | own, change if `mut`, drop | **No** |
| `&String` | read | Yes |
| `&mut String` | read and change | Yes |

- For strings, prefer `&str`, see [[Data Types#Slices]]
