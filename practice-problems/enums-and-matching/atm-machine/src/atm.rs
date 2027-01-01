pub enum ATM {
    CheckBalance,
    Deposit(i32),
    Withdraw(i32),
    History,
    Exit,
}

pub fn do_action(action: &ATM, balance: &mut i32, total_withdrawn: &mut i32) {
    match action {
        ATM::CheckBalance => println!("Current Balance: {balance}"),
        ATM::Deposit(amount) => {
            if !(1..=20000).contains(amount) {
                println!("Must Deposit a Value between 1 & 20000 (inclusive)");
                return;
            }

            if *amount % 100 != 0 {
                println!("Must Deposit a Value that is a multiple of 100");
                return;
            }

            *balance += *amount;
            println!("Deposited {}. Current Balance: {}", amount, *balance);
        }
        ATM::Withdraw(amount) => {
            if *amount < 1 {
                println!("Must Withdraw a Value more than 0");
                return;
            }

            if *amount % 100 != 0 {
                println!("Must Withdraw a Value that is a multiple of 100");
                return;
            }

            if *total_withdrawn + *amount > 10000 {
                println!("Daily Limit of Withdrawing reached");
                return;
            }

            if *amount > *balance {
                println!("Not enough funds");
                return;
            }

            *balance -= *amount;
            *total_withdrawn += *amount;
            println!("Withdrawn {}. Current Balance: {}", amount, *balance);
        }
        ATM::History => todo!(),
        ATM::Exit => {
            println!("Adios!");
        }
    }
}
