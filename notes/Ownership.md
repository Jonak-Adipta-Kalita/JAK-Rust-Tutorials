# Ownership
- "*A set of rules, **checked by the Compiler**, for how memory is managed*"
- No Garbage Collector, no manual `free`, and *no runtime cost*
- Break a rule -> it doesn't compile

## Stack and Heap
| | Stack | Heap |
|---|---|---|
| Order | LIFO (push / pop) | allocator finds a free spot |
| Size | known, fixed at Compile Time | unknown or can change |
| Speed | faster | slower, follow a pointer |

- Function call -> arguments and locals are pushed, popped when it ends
- Ownership is mainly about managing **Heap** data

## The Rules
1. Each value has an **owner**
2. Only **one owner** at a time
3. Owner goes out of scope -> value is **dropped**

## Scope
```rust
{                       // s not valid yet
    let s = "hello";    // valid from here
}                       // scope over, s is gone
```

## String, the running Example
- [[Strings|String]] owns **Heap** data, so it shows what Ownership does
- It is freed by **`drop`**, called automatically at the closing `}` of the owner (same idea as **RAII** in C++)

## Move
```rust
let s1 = String::from("hello");
let s2 = s1;          // copies ptr, len, cap. NOT the heap data, see [[Strings#In Memory]]
// println!("{s1}");  // error[E0382]: borrow of moved value
```
- `s1` becomes **invalid**, or both would free the same memory (**Double Free**)
- Like a shallow copy, *plus* the original is invalidated -> **Move**
- Rust **never** deep copies automatically, so any automatic copy is cheap
- **\*** C++ `s2 = s1` makes a *deep copy*, Rust *moves*

### Assigning a new value
```rust
let mut s = String::from("hello");
s = String::from("ahoy");     // "hello" is dropped immediately
println!("{s}, world!");      // ahoy, world!
```

## Clone
- Explicit **deep copy**, may be expensive
```rust
let s1 = String::from("hello");
let s2 = s1.clone();
println!("{s1} {s2}");        // both valid
```

## Copy
- Stack only types are **copied**, the original stays valid
```rust
let x = 5;
let y = x;
println!("{x} {y}");
```
- **`Copy` types**: all integers, floats, `bool`, `char`
    - Tuples *only if* every part is `Copy` -> `(i32, i32)` yes, `(i32, String)` no
- **\*** A type can't be `Copy` if it, or any part of it, implements `Drop` (see [[Traits]])

## Functions
- Passing a value **moves or copies**, same as assignment
```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);      // s moved, unusable now
    let x = 5;
    makes_copy(x);           // x still usable
}
fn takes_ownership(text: String) { println!("{text}"); }  // dropped here
fn makes_copy(n: i32) { println!("{n}"); }
```

## Return Values
- Returning also **transfers ownership**
```rust
fn gives() -> String {
    String::from("yours")
}
fn takes_and_gives_back(a: String) -> String {
    a
}
```
- To keep using an argument you'd have to return it back in a tuple
```rust
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
```
- Too much ceremony -> use [[References & Borrowing]]
