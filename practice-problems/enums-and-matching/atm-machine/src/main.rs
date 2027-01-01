// 3. ATM (one customer, one run of the program).
// Start: PIN 1234, balance 5000.
// Step 1: ask for the PIN. 3 wrong tries = "Card blocked", program ends.
// Step 2: show the menu in a loop:
//         1 balance, 2 deposit, 3 withdraw, 4 history, 0 exit
// Step 3: deposit must be > 0, a multiple of 100, and at most 20000 per deposit.
// Step 4: withdraw, check in this order and print the first failure:
//         a) amount > 0
//         b) multiple of 100
//         c) total withdrawn this run stays <= 10000
//         d) amount <= balance
// Step 5: history shows the last 5 successful deposits/withdrawals, oldest first.
//         A 6th pushes out the 1st. If empty: "No transactions yet".
// Step 6: exit prints the final balance.
// Always: bad input (letters, unknown menu choice) must not crash; ask again.
// Rule: each failure reason in steps 3 and 4 is its own enum variant.
// Tests: withdraw 6000 at the start -> not enough funds.
//        then deposit 20000, withdraw 6000 (works), withdraw 4100 -> daily limit.

use std::io::{self, Write};

const PIN: u16 = 1234;
const BALANCE: u16 = 5000;

enum ATM {
    Balance,
    Deposit(u32),
    Withdraw(u32),
    History,
    Exit,
}

fn sign_in() {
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

        if pin == PIN {
            signed_in = true;
            break;
        } else {
            println!("Incorrect PIN. {} attempt(s) remaining.", 1 - i);
        }
    }

    println!();
    if signed_in {
        println!("Access granted! Your balance is ${}.", BALANCE);
    } else {
        println!("Too many failed attempts. Card Blocked");
    }
    println!();
}

fn main() {
    sign_in();
}
