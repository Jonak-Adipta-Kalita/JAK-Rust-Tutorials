use std::io::{self, Write};

fn main() {
    print!(">> ");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut name = String::new();

    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    name = name.trim().to_string();

    println!("Hello, {name}!")
}
