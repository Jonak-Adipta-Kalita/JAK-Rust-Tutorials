# Variables & Mutability
- "*Variables are **immutable by default**, you opt into change with `mut`*"
- **\*** Keywords are reserved, can't be used as names (full list in the book's Appendix A)

## let and mut
```rust
fn main() {
    let x = 5;
    // x = 6;             // error[E0384]: cannot assign twice to immutable variable
    println!("x is {x}");

    let mut y = 5;
    println!("y is {y}");
    y = 6;                // fine
    println!("y is {y}");
}
```
- Opposite of C++, where you add `const` to *stop* change
- `mut` also tells the reader "this one changes"

## Constants
```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

| | `let` | `const` |
|---|---|---|
| Can use `mut`? | Yes | **Never** |
| Type annotation | Optional (usually inferred) | **Required** |
| Where | inside a block, like a function | *any* scope, incl. global |
| Value | can be computed at runtime | only a **constant expression** |

- Naming: `UPPER_SNAKE_CASE`
- Lives for the *whole program*, within the scope it is declared in
- Use it to name hardcoded values

## Shadowing
- "*Declaring a **new** variable with the same name, using `let` again*"
```rust
fn main() {
    let x = 5;
    let x = x + 1;              // 6
    {
        let x = x * 2;
        println!("inner: {x}");  // 12
    }
    println!("outer: {x}");      // 6, inner shadow ended
}
```
- The **type can change**
```rust
let spaces = "   ";          // &str
let spaces = spaces.len();   // usize
```

### Shadowing vs mut
| | Shadowing | `mut` |
|---|---|---|
| Needs `let` again | Yes | No |
| Can change type | **Yes** | No -> `error[E0308]: mismatched types` |
| Result stays immutable | Yes | No |
