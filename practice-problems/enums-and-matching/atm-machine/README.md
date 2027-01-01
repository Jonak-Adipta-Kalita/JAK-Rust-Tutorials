# ATM

One customer, one run of the program.

**Starting values:** PIN `1234`, balance `5000`

## Flow

### Step 1: PIN

- Ask for the PIN.
- After 3 wrong tries, print `Card blocked` and end the program.

### Step 2: Menu

Show the menu in a loop:

| Choice | Action   |
|--------|----------|
| 1      | Balance  |
| 2      | Deposit  |
| 3      | Withdraw |
| 4      | History  |
| 0      | Exit     |

### Step 3: Deposit

The amount must be:

- greater than 0
- a multiple of 100
- at most 20000 per deposit

### Step 4: Withdraw

Check in this order and print the first failure:

1. Amount is greater than 0.
2. Amount is a multiple of 100.
3. Total withdrawn this run stays at or below 10000.
4. Amount is at most the balance.

### Step 5: History

- Show the last 5 successful deposits and withdrawals, oldest first.
- A 6th transaction pushes out the 1st.
- If there are none, print `No transactions yet`.

### Step 6: Exit

Print the final balance.

## Rules

- Bad input (letters, unknown menu choice) must not crash the program. Ask again.
- Each failure reason in Steps 3 and 4 is its own enum variant.

## Tests

| # | Action                 | Expected result  |
|---|------------------------|------------------|
| 1 | Withdraw 6000 at start | Not enough funds |
| 2 | Deposit 20000          | Success          |
| 3 | Withdraw 6000          | Success          |
| 4 | Withdraw 4100          | Daily limit      |
