# Instructions

You are the librarian, and keep a ledger with the accounts of the people who use the library.
Each transaction is a number of cents: a positive number is a new fine, and a negative number is a payment.
The balance of an account is what the person owes to the library.

## 1. Work out the final balance

Nobody can pay more than they owe.
If a payment is larger than the balance, only the part that is owed is accepted, so the balance never goes below zero.

Complete the function `final_balance`.
It takes the balance at the start and the transactions, and returns the balance after all of them.

```rust
final_balance(100, &[50, -200, 30]); // => 30
```

After the fine of 50, the balance is 150.
The payment of 200 brings it down to 0, and then the last fine makes it 30.

## 2. Read an account number

The scanner reads the number of an account as single digits.

Complete the function `account_number`.
It takes the digits, and returns the number that they make.

```rust
account_number(&[4, 0, 7]); // => 407
```

## 3. Summarize the transactions

Complete the function `summarize`.
It takes the transactions, and returns a `Summary` with the sum of all the fines and the sum of all the payments.
Both are positive numbers.

```rust
summarize(&[50, -30, -20, 100]); // => Summary { fines: 150, payments: 50 }
```

## 4. List the running balance

Complete the function `running_balance`.
It takes the transactions, and returns a vector with the balance after each of them.
The balance starts at 0.
In this list it can go below zero, which shows you that something is wrong.

```rust
running_balance(&[50, -30, -20, 100]); // => [50, 20, 0, 100]
```

## 5. Work out the opening hours

The library is open for as long as somebody is there.
Each shift is a tuple of the hours at which it starts and ends.

Complete the function `opening_hours`.
It takes the shifts of a day, and returns a tuple with the earliest start and the latest end.
You need not look for gaps between the shifts.
If there are no shifts, it returns `None`.

```rust
opening_hours(&[(12, 17), (9, 13), (15, 20)]); // => Some((9, 20))
```
