#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub fines: i32,
    pub payments: i32,
}

pub fn final_balance(opening: i32, transactions: &[i32]) -> i32 {
    todo!("return the balance after {transactions:?}, starting with {opening}")
}

pub fn account_number(digits: &[u32]) -> u32 {
    todo!("turn the digits {digits:?} into a number")
}

pub fn summarize(transactions: &[i32]) -> Summary {
    todo!("add up the fines and the payments in {transactions:?}")
}

pub fn running_balance(transactions: &[i32]) -> Vec<i32> {
    todo!("return the balance after each of {transactions:?}")
}

pub fn opening_hours(shifts: &[(u32, u32)]) -> Option<(u32, u32)> {
    todo!("return the opening hours for the shifts {shifts:?}")
}
