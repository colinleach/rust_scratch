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
        todo!("add {self:?} and {other:?}")
    }
}

impl Neg for HyperiaDollars {
    type Output = HyperiaDollars;

    fn neg(self) -> HyperiaDollars {
        todo!("change the sign of {self:?}")
    }
}

// TODO: implement `Sub` for `HyperiaDollars`

pub fn change(paid: HyperiaDollars, price: HyperiaDollars) -> HyperiaDollars {
    todo!("return the change for {paid:?} and a price of {price:?}")
}

impl Mul<i64> for HyperiaDollars {
    type Output = HyperiaDollars;

    fn mul(self, factor: i64) -> HyperiaDollars {
        todo!("multiply {self:?} by {factor}")
    }
}

impl Mul<ExchangeRate> for UsDollars {
    type Output = HyperiaDollars;

    fn mul(self, rate: ExchangeRate) -> HyperiaDollars {
        todo!("change {self:?} into Hyperia dollars at {rate:?}")
    }
}

pub fn total(amounts: &[HyperiaDollars]) -> HyperiaDollars {
    todo!("add up {amounts:?}")
}
