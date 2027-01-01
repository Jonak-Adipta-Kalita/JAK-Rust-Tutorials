# Structs
- "*A custom [[Data Types|Data Type]] that packages **named**, related values*"
- Like a tuple, but each part has a name, so order doesn't matter

## Define and Instantiate
```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let mut user1 = User {
        email: String::from("a@example.com"),
        username: String::from("meow"),
        active: true,
        sign_in_count: 1,
    };
    user1.email = String::from("b@example.com");   // dot notation
}
```
- **\*** The *whole* instance is `mut` or not, no single mutable fields

### Field Init Shorthand
- Variable name = field name -> write it once
```rust
struct User { username: String, active: bool }

fn build_user(username: String) -> User {
    User { username, active: true }
}
```

### Struct Update Syntax
```rust
struct User { email: String, username: String, active: bool }

fn main() {
    let user1 = User {
        email: String::from("a@x.com"),
        username: String::from("meow"),
        active: true,
    };
    let user2 = User {
        email: String::from("b@x.com"),
        ..user1                       // the rest, must be LAST
    };
    println!("{}", user1.email);      // fine, not taken
    // println!("{}", user1.username); // error, moved
    println!("{} {}", user2.username, user1.active);  // bool is Copy
}
```
- **\*** It works like `=`, so it **moves**, see [[Ownership#Move]]

## Tuple Structs and Unit-Like Structs
```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
struct AlwaysEqual;                // no fields

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    let Point(x, y, z) = origin;   // destructure, needs the type name
    let first = black.0;
    let subject = AlwaysEqual;
}
```
- `Color` and `Point` are **different types**, even with the same fields
- Unit-like -> useful to implement [[Traits]] on a type with no data

## Ownership of Fields
- Use owned types (`String`) so the instance owns its data
- A reference field (`&str`) needs [[Lifetimes]], or it won't compile

## Printing
```rust
#[derive(Debug)]
struct Rectangle { width: u32, height: u32 }

fn main() {
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale),   // prints and returns the value
        height: 50,
    };
    println!("{rect:?}");          // one line
    println!("{rect:#?}");         // pretty
    dbg!(&rect);                   // pass & to keep ownership
}
```
- `{}` needs `Display`, structs don't have it by default
- `#[derive(Debug)]` -> enables `{:?}`, see [[Traits]]

| | `println!` | `dbg!` |
|---|---|---|
| Output | stdout | **stderr** |
| Shows file and line | No | Yes |
| Ownership | borrows | takes it, and returns it |

## Methods
- "*Functions defined in an `impl` block, first parameter is `self`*"
```rust
#[derive(Debug)]
struct Rectangle { width: u32, height: u32 }

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn width(&self) -> bool {           // same name as a field is allowed
        self.width > 0
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    fn square(size: u32) -> Self {      // no self: Associated Function
        Self { width: size, height: size }
    }
}

fn main() {
    let a = Rectangle { width: 30, height: 50 };
    let b = Rectangle::square(10);
    if a.width() {                      // method
        println!("{} {}", a.width, a.can_hold(&b));  // field, method
    }
    println!("{}", a.area());
}
```

| First parameter | Meaning |
|---|---|
| `&self` | borrow, read (short for `self: &Self`) |
| `&mut self` | borrow, change |
| `self` | take ownership, e.g. to transform into something else |

- `Self` -> the type of the `impl` block
- **Associated Functions** -> everything in `impl`, call ones without `self` using `::` (like `String::from`)
- **Getters** -> a method named like a field, to expose it read only
- **Automatic Referencing** -> no `->` like C++, `a.area()` adds `&`, `&mut` or `*` for you
- A type can have **multiple** `impl` blocks
