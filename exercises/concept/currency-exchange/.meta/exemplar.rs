pub fn exchange_money(budget: f64, exchange_rate: f64) -> f64 {
    budget / exchange_rate
}

pub fn get_change(budget: f64, exchanging_value: f64) -> f64 {
    budget - exchanging_value
}

pub fn get_value_of_bills(denomination: u32, number_of_bills: u32) -> u32 {
    denomination * number_of_bills
}

pub fn get_number_of_bills(amount: f64, denomination: u32) -> u32 {
    amount as u32 / denomination
}

pub fn get_leftover_of_bills(amount: f64, denomination: u32) -> f64 {
    amount % denomination as f64
}

pub fn exchangeable_value(budget: f64, exchange_rate: f64, spread: u32, denomination: u32) -> u32 {
    let fee = exchange_rate * spread as f64 / 100.0;
    let amount = exchange_money(budget, exchange_rate + fee);
    let number_of_bills = get_number_of_bills(amount, denomination);
    get_value_of_bills(denomination, number_of_bills)
}
