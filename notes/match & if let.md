# match
- "*Compares a value against **patterns**, and runs the first arm that fits*"
- Mostly used with [[Enums]]

## Basics
```rust
enum Coin { Penny, Nickel, Dime, Quarter }

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");   // { } for several lines
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```
- `pattern => expression,` | the whole `match` is an **Expression**
- Condition can be *any type*, unlike `if` which needs `bool`
- No fall through, no `break`

## Binding Values
```rust
#[derive(Debug)]
enum UsState { Alabama, Alaska }
enum Coin { Penny, Quarter(UsState) }

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Quarter(state) => {
            println!("Quarter from {state:?}");
            25
        }
    }
}
```

## Matching Option
```rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
```

## Exhaustive
- **\*** Every possibility *must* be covered, else `error[E0004]`
    - Forgetting `None` won't compile

## Catch-all and _
```rust
fn move_player(n: u8) {}
fn reroll() {}

fn main() {
    let dice_roll = 9;
    match dice_roll {
        3 => println!("fancy hat"),
        7 => println!("lose hat"),
        other => move_player(other),   // binds the value
    }
    match dice_roll {
        3 => (),                       // () -> do nothing
        _ => reroll(),                 // _ -> ignore the value
    }
}
```
- Catch-all goes **last**, arms are checked in order

## if let
- When you care about **one** pattern only
```rust
let config_max = Some(3u8);

if let Some(max) = config_max {
    println!("max is {max}");
} else {
    println!("not set");
}
```
- Same as a `match` with `_ => ...`
- Shorter, but you **lose the exhaustive check**

## let else
- "*Bind if it matches, otherwise **leave***" -> keeps the main path flat
```rust
fn describe(x: Option<i32>) -> Option<String> {
    let Some(n) = x else {
        return None;            // must diverge: return, break, panic!, ...
    };
    Some(format!("got {n}"))    // n usable from here on
}
```

## Which one?
| Want | Use |
|---|---|
| Handle every case | `match` |
| One case, maybe an `else` | `if let` |
| One case, or exit early | `let ... else` |
