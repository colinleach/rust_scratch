pub fn exchange_money(budget: f64, exchange_rate: f64) -> f64 {
    todo!("exchange {budget} at a rate of {exchange_rate}")
}

pub fn get_change(budget: f64, exchanging_value: f64) -> f64 {
    todo!("return what is left of {budget} after exchanging {exchanging_value}")
}

pub fn get_value_of_bills(denomination: u32, number_of_bills: u32) -> u32 {
    todo!("return the value of {number_of_bills} bills of {denomination}")
}

pub fn get_number_of_bills(amount: f64, denomination: u32) -> u32 {
    todo!("return the number of bills of {denomination} in {amount}")
}

pub fn get_leftover_of_bills(amount: f64, denomination: u32) -> f64 {
    todo!("return what is left of {amount} after paying out bills of {denomination}")
}

pub fn exchangeable_value(budget: f64, exchange_rate: f64, spread: u32, denomination: u32) -> u32 {
    todo!(
        "exchange {budget} at {exchange_rate} with a spread of {spread}, in bills of {denomination}"
    )
}
