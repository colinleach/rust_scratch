#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub fines: i32,
    pub payments: i32,
}

pub fn final_balance(opening: i32, transactions: &[i32]) -> i32 {
    transactions
        .iter()
        .fold(opening, |balance, amount| (balance + amount).max(0))
}

pub fn account_number(digits: &[u32]) -> u32 {
    digits.iter().fold(0, |code, digit| code * 10 + digit)
}

pub fn summarize(transactions: &[i32]) -> Summary {
    let start = Summary {
        fines: 0,
        payments: 0,
    };
    transactions.iter().fold(start, |summary, amount| {
        if *amount > 0 {
            Summary {
                fines: summary.fines + amount,
                ..summary
            }
        } else {
            Summary {
                payments: summary.payments - amount,
                ..summary
            }
        }
    })
}

pub fn running_balance(transactions: &[i32]) -> Vec<i32> {
    transactions
        .iter()
        .fold(Vec::new(), |mut balances, amount| {
            let previous = match balances.last() {
                Some(balance) => *balance,
                None => 0,
            };
            balances.push(previous + amount);
            balances
        })
}

pub fn opening_hours(shifts: &[(u32, u32)]) -> Option<(u32, u32)> {
    shifts
        .iter()
        .copied()
        .reduce(|(start, end), shift| (start.min(shift.0), end.max(shift.1)))
}
