pub fn interest_rate(balance: f64) -> f64 {
    if balance < 1000.0 {
        0.5
    } else if balance < 5000.0 {
        1.621
    } else {
        2.475
    }
}

pub fn annual_balance_update(balance: f64) -> f64 {
    balance + balance * interest_rate(balance) / 100.0
}

pub fn balance_after_years(balance: f64, years: u32) -> f64 {
    let mut balance = balance;
    let mut year = 0;
    while year < years {
        balance = annual_balance_update(balance);
        year += 1;
    }
    balance
}

pub fn years_until_desired_balance(balance: f64, target_balance: f64) -> u32 {
    let mut balance = balance;
    let mut years = 0;
    while balance < target_balance {
        balance = annual_balance_update(balance);
        years += 1;
    }
    years
}
