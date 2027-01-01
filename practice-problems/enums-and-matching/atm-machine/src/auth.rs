use std::io::{self, Write};

pub fn sign_in() -> bool {
    let mut signed_in = false;

    for i in 0..3 {
        print!("What is the PIN >> ");

        let mut pin = String::new();
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin()
            .read_line(&mut pin)
            .expect("Failed to read line");

        let pin: u16 = match pin.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input. Please enter numbers only.");
                continue;
            }
        };

        if pin == crate::PIN {
            signed_in = true;
            break;
        } else {
            println!("Incorrect PIN. {} attempt(s) remaining.", 3 - 1 - i);
        }
    }

    println!();
    if signed_in {
        println!("Access granted! Your balance is ${}.", crate::BALANCE);
    } else {
        println!("Too many failed attempts. Card Blocked");
    }
    println!();

    signed_in
}
