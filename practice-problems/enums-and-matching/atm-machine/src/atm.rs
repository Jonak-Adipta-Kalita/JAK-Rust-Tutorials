#[derive(Debug)]
pub enum ATM {
    CheckBalance,
    Deposit(i32),
    Withdraw(i32),
    History,
    Exit,
}

#[derive(Debug)]
pub enum TxError {
    NotPositive,
    NotMultipleOf100,
    DepositTooLarge,
    WithdrawDailyLimit,
    WithdrawInsufficientFunds,
}

impl TxError {
    pub fn message(&self) -> &str {
        match self {
            TxError::NotPositive => "Amount must be more than 0",
            TxError::NotMultipleOf100 => "Amount must be a multiple of 100",
            TxError::DepositTooLarge => "You can deposit at most 20000 at a time",
            TxError::WithdrawDailyLimit => "Daily withdrawal limit of 10000 exceeded",
            TxError::WithdrawInsufficientFunds => "Not enough funds",
        }
    }

    fn check_deposit(amount: i32) -> Option<TxError> {
        if amount <= 0 {
            Some(TxError::NotPositive)
        } else if amount % 100 != 0 {
            Some(TxError::NotMultipleOf100)
        } else if amount > 20000 {
            Some(TxError::DepositTooLarge)
        } else {
            None
        }
    }

    pub fn check_withdraw(amount: i32, total_withdrawn: i32, balance: i32) -> Option<TxError> {
        if amount <= 0 {
            Some(TxError::NotPositive)
        } else if amount % 100 != 0 {
            Some(TxError::NotMultipleOf100)
        } else if amount + total_withdrawn > 10000 {
            Some(TxError::WithdrawDailyLimit)
        } else if balance < amount {
            Some(TxError::WithdrawInsufficientFunds)
        } else {
            None
        }
    }
}

pub fn do_action(
    action: &ATM,
    balance: &mut i32,
    total_withdrawn: &mut i32,
    history: &mut [Option<Record>; 5],
) {
    match action {
        ATM::CheckBalance => println!("Current Balance: {balance}"),
        ATM::Deposit(amount) => {
            if let Some(error) = TxError::check_deposit(*amount) {
                println!("{}", error.message());
                return;
            };

            *balance += *amount;
            println!("Deposited {}. Current Balance: {}", amount, *balance);
            Record::add_record(history, Record::Deposited(*amount));
        }
        ATM::Withdraw(amount) => {
            if let Some(error) = TxError::check_withdraw(*amount, *total_withdrawn, *balance) {
                println!("{}", error.message());
                return;
            };

            *balance -= *amount;
            *total_withdrawn += *amount;
            println!("Withdrawn {}. Current Balance: {}", amount, *balance);
            Record::add_record(history, Record::Withdrew(*amount));
        }
        ATM::History => {
            if history[0].is_none() {
                println!("No transactions yet");
                return;
            }

            println!("Recent transactions:");
            for slot in history.iter() {
                if let Some(record) = slot {
                    match record {
                        Record::Deposited(amount) => println!("  Deposited {amount}"),
                        Record::Withdrew(amount) => println!("  Withdrew {amount}"),
                    }
                }
            }
        }
        ATM::Exit => {
            println!("Adios!");
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Record {
    Deposited(i32),
    Withdrew(i32),
}

impl Record {
    pub fn add_record(history: &mut [Option<Record>; 5], record: Record) {
        for i in 0..history.len() {
            if history[i].is_none() {
                history[i] = Some(record);
                return;
            }
        }

        for i in 0..history.len() - 1 {
            history[i] = history[i + 1];
        }

        history[history.len() - 1] = Some(record);
    }
}
