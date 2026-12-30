# Strings
- "*Growable, **UTF-8** encoded text*"
- Part of [[Primitive Data Types]] | not a primitive, `String` comes from the standard library

## String vs &str
| | `String` | `&str` |
|---|---|---|
| What | owned text | borrowed view of text, a [[Slices|Slice]] |
| Data lives | Heap | wherever it points (binary, Heap, ...) |
| Can grow | Yes, with `mut` | No |
| Owns the data | Yes | No |

- **Literal** `"hello"` -> type `&str`, stored *inside the binary*, immutable

## Creating
```rust
let a = String::new();              // empty
let b = String::from("hello");
let c = "hello".to_string();
```
- `::` -> `new` and `from` are *namespaced* under `String`

## In Memory
```
String (Stack)         Heap
ptr      --------->    h e l l o
len  5
cap  5
```
- `len` -> **bytes** in use | `cap` -> bytes received from the allocator
- Assigning it **moves**, `.clone()` deep copies, see [[Ownership#Move]]

## Updating
```rust
let mut s = String::from("foo");
s.push_str("bar");       // add a &str
s.push('!');             // add one char
s.clear();               // now ""
```

## Joining
```rust
let s1 = String::from("Hello, ");
let s2 = String::from("world");
let s3 = s1 + &s2;       // s1 is MOVED, s2 is only borrowed
println!("{s3} {s2}");
```
- **\*** `s1` can't be used after `+`
```rust
let (a, b) = (String::from("tic"), String::from("tac"));
let joined = format!("{a}-{b}");   // takes no ownership
println!("{a} {b} {joined}");
```
- Many pieces? -> `format!` is easier to read

## UTF-8 and Indexing
- **\*** `s[0]` is an **error**, unlike C++
    - A character can take 1 to 4 **bytes**, so byte $i$ may not be a character
```rust
let s = String::from("héllo");
s.len();                  // 6, bytes not characters
s.chars().count();        // 5
s.chars().nth(1);         // Some('é'), walks from the start
s.bytes().nth(1);         // Some(195), raw byte
for c in s.chars() {
    print!("{c} ");
}
```
- `char` -> a Unicode Scalar Value, which may still not be a whole *visible* letter
- Slicing by bytes works, but *panics* inside a character -> [[Slices#String Slices]]

## Useful Methods
```rust
let s = String::from("  Hello World  ");
s.is_empty();
s.contains("World");
s.trim();                        // &str without outer whitespace
s.to_uppercase();                // new String
s.replace("World", "Rust");      // new String
for word in s.split_whitespace() {
    println!("{word}");
}
```

## As Parameters
- Read only -> take `&str` | need to change it -> `&mut String` | need to keep it -> `String`
- See [[References & Borrowing]]
