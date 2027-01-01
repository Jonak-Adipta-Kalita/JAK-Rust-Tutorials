# Enums
- "*A type that is **exactly one** of a set of possible **Variants***"
- Part of [[Data Types]] | [[Structs]] group fields, Enums pick one of many
- Read them with [[match & if let]]

## Basics
```rust
enum IpAddrKind { V4, V6 }

fn route(kind: IpAddrKind) {}

fn main() {
    route(IpAddrKind::V4);      // variants are namespaced with ::
    route(IpAddrKind::V6);
}
```

## Data inside Variants
```rust
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
}
```
- Each variant can hold **different types and amounts** of data
- The variant name also works as a *constructor function*
- The standard library has its own `IpAddr`, its variants hold structs

```rust
enum Message {
    Quit,                        // nothing
    Move { x: i32, y: i32 },     // named fields, like a struct
    Write(String),               // one value
    ChangeColor(i32, i32, i32),  // several values
}

impl Message {
    fn call(&self) {}
}

fn main() {
    let m = Message::Write(String::from("hello"));
    m.call();
}
```
- All four are **one type**, so one function can take any of them
- Enums can have methods too
- Unlike C++ `enum class`, variants carry data (closer to `std::variant`)

## Option
- "*A value that is either **something** or **nothing***"
- Rust has **no null**
```rust
enum Option<T> {
    None,
    Some(T),
}
```
- `Option`, `Some`, `None` are in the **prelude**, no `Option::` needed
- `<T>` -> generic, see [[Generics]]
```rust
let some_number = Some(5);             // Option<i32>
let some_char = Some('e');             // Option<char>
let absent: Option<i32> = None;        // type must be written
```
- **\*** `Option<i8>` and `i8` are different types
```rust
let x: i8 = 5;
let y: Option<i8> = Some(5);
// let sum = x + y;      // error[E0277]
```
- You **have to** handle `None` before using the value, so no null pointer surprises
