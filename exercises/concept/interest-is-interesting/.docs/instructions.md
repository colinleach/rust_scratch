# Instructions

In this exercise, you will be working with savings accounts.
Each year, the bank adds interest to the *balance*, the amount of money in the account.

You have four tasks, all about the balance and its interest.

## 1. Find the interest rate

The bank gives a higher interest rate to those who save more:

| Balance                 | Interest rate |
| ----------------------- | ------------- |
| less than 1000          | 0.5%          |
| from 1000 to below 5000 | 1.621%        |
| 5000 or more            | 2.475%        |

Complete the function `interest_rate`.
It takes the balance, which is never negative, and returns the interest rate as a percentage.

```rust
interest_rate(200.0); // => 0.5
```

## 2. Update the balance after one year

After a year, the interest is added to the balance.
A balance of 200 earns 0.5% interest, which is 1, so the new balance is 201.

Complete the function `annual_balance_update`.
It takes the balance at the start of a year, and returns the balance at the end of it.

```rust
annual_balance_update(200.0); // => 201.0
```

## 3. Calculate the balance after several years

Complete the function `balance_after_years`.
It takes two arguments:

- the balance now;
- the number of years.

It returns the balance after that many years.
Each year's interest is worked out from the balance at the start of that year, so the rate may go up on the way.

```rust
balance_after_years(200.0, 2); // => 202.005
```

## 4. Calculate the years before reaching the desired balance

Complete the function `years_until_desired_balance`.
It takes two arguments:

- the balance now, which is more than zero;
- the balance that the owner would like to have.

It returns the smallest number of years after which the balance is at least the desired one.
If the owner has enough money already, that is 0.

```rust
years_until_desired_balance(200.75, 214.88); // => 14
```
