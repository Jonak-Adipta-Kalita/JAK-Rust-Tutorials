# Functions & Comments
- "*`fn` declares a Function, `main` is the entry point*"
- Names in `snake_case` (variables too)
- Order doesn't matter: can be defined *after* the caller, just needs to be in a visible scope (no prototypes like C++)

## Parameters
```rust
fn main() {
    print_measurement(5, 'h');   // 5h
}

fn print_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
```
- **\*** Types are **required** in the signature
    - So the compiler rarely needs them elsewhere, and errors are clearer
- **Parameter** -> in the definition | **Argument** -> value passed in

## Statements vs Expressions
- "*Rust is an **Expression-based** language*"
- **Statement** -> does something, returns *no value*
    - `let y = 6;`, function definitions
- **Expression** -> *evaluates* to a value
    - `5 + 6`, function calls, macro calls, `{ }` blocks, `if`, `loop`

```rust
let y = {
    let x = 3;
    x + 1          // no semicolon -> value of the block
};                 // y = 4
```
- **\*** Adding `;` turns an Expression into a Statement
- `let x = (let y = 6);` -> *error*, coz `let` returns nothing
    - So no `x = y = 6` like in C++

## Return Values
- Type goes after `->`
- The **last expression** is returned, `return` is for leaving *early*
```rust
fn five() -> i32 {
    5
}

fn plus_one(x: i32) -> i32 {
    x + 1          // x + 1;  would be an error
}
```
- With the `;` -> `error[E0308]: mismatched types`, expected `i32`, found `()`

## Comments
```rust
// line comment, repeat // on every line
let lucky_number = 7; // at the end of a line
```
- Usual style: on its own line, *above* the code
- **Documentation Comments** (`///`) also exist (see [[Cargo & Documentation]])
