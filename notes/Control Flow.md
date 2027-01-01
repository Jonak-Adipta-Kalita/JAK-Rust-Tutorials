# Control Flow
## if
```rust
let number = 6;

if number % 4 == 0 {
    println!("divisible by 4");
} else if number % 3 == 0 {
    println!("divisible by 3");
} else {
    println!("neither");
}
```
- No `( )` needed around the condition, `{ }` are **required**
- **\*** Condition *must* be a `bool`, no truthy values
    - `if number {` -> error | write `if number != 0 {`
- Only the **first** true arm runs
- Too many `else if` -> use [[match & if let]]

### if in let
- `if` is an Expression (Rust's version of the ternary)
```rust
let condition = true;
let number = if condition { 5 } else { 6 };
```
- **\*** All arms must give the **same type**
    - `{ 5 } else { "six" }` -> `error[E0308]`

## Loops
- Three kinds: `loop`, `while`, `for`
- `break` -> exit | `continue` -> next iteration

### loop
- Repeats *forever* until `break` (or Ctrl+C)
- **Returns a value** with `break <value>`, handy for retrying something
```rust
let mut counter = 0;

let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;
    }
};                          // result = 20
```

### Loop Labels
- `break` / `continue` act on the **innermost** loop, a label picks another
- Labels start with a single quote
```rust
let mut count = 0;
'counting_up: loop {
    let mut remaining = 10;
    loop {
        if remaining == 9 {
            break;                  // inner only
        }
        if count == 2 {
            break 'counting_up;     // outer
        }
        remaining -= 1;
    }
    count += 1;
}                                   // count ends at 2
```

### while
```rust
let mut number = 3;
while number != 0 {
    println!("{number}!");
    number -= 1;
}
println!("LIFTOFF!!!");
```

### for
```rust
let a = [10, 20, 30, 40, 50];
for element in a {
    println!("{element}");
}

for number in (1..4).rev() {   // 3, 2, 1
    println!("{number}!");
}
```
- `1..4` is a **Range**, the end is *excluded*
- **Most used** loop, even for "do this $n$ times"
- Better than `while` + index:
    - No out of bounds *panic* if the length changes
    - No bounds check on every iteration
