mod atm;
mod auth;

use atm::ATM;

const PIN: u16 = 1234;
const BALANCE: i32 = 5000;

fn main() {
    if !auth::sign_in() {
        return;
    }

    let script = [
        ATM::CheckBalance,   // 5000
        ATM::Withdraw(6000), // fails: not enough funds
        ATM::Deposit(250),   // fails: not a multiple of 100
        ATM::Deposit(20000), // balance 25000
        ATM::Withdraw(6000), // balance 19000
        ATM::Withdraw(4100), // fails: daily limit
        ATM::History,
        ATM::Exit,
    ];

    let mut balance = BALANCE;
    let mut total_withdrawn = 0;

    let mut history: [Option<atm::Record>; 5] = [None; 5];

    for action in &script {
        atm::do_action(action, &mut balance, &mut total_withdrawn, &mut history);

        if let ATM::Exit = action {
            break;
        }
    }
}
