use std::ops::Sub;
use std::ops::{Add, Mul, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HyperiaDollars(pub i64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UsDollars(pub i64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExchangeRate(pub i64);

impl Add for HyperiaDollars {
    type Output = HyperiaDollars;

    fn add(self, other: HyperiaDollars) -> HyperiaDollars {
        HyperiaDollars(self.0 + other.0)
    }
}

impl Neg for HyperiaDollars {
    type Output = HyperiaDollars;

    fn neg(self) -> HyperiaDollars {
        HyperiaDollars(-self.0)
    }
}
impl Sub for HyperiaDollars {
    type Output = HyperiaDollars;

    fn sub(self, other: HyperiaDollars) -> HyperiaDollars {
        HyperiaDollars(self.0 - other.0)
    }
}
pub fn change(paid: HyperiaDollars, price: HyperiaDollars) -> HyperiaDollars {
    paid - price
}

impl Mul<i64> for HyperiaDollars {
    type Output = HyperiaDollars;

    fn mul(self, factor: i64) -> HyperiaDollars {
        HyperiaDollars(self.0 * factor)
    }
}

impl Mul<ExchangeRate> for UsDollars {
    type Output = HyperiaDollars;

    fn mul(self, rate: ExchangeRate) -> HyperiaDollars {
        HyperiaDollars(self.0 * rate.0)
    }
}

pub fn total(amounts: &[HyperiaDollars]) -> HyperiaDollars {
    let mut total = HyperiaDollars(0);
    for amount in amounts {
        total = total + *amount;
    }
    total
}
