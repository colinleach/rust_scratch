#[derive(Debug, Clone, PartialEq)]
pub enum Pizza {
    Margherita,
    Caprese,
    Formaggio,
    ExtraSauce(Box<Pizza>),
    ExtraToppings(Box<Pizza>),
}

impl Pizza {
    pub fn add_sauce(self) -> Self {
        Self::ExtraSauce(Box::new(self))
    }

    pub fn add_toppings(self) -> Self {
        Self::ExtraToppings(Box::new(self))
    }

    pub fn price(&self) -> u32 {
        match self {
            Self::Margherita => 7,
            Self::Caprese => 9,
            Self::Formaggio => 10,
            Self::ExtraSauce(pizza) => pizza.price() + 1,
            Self::ExtraToppings(pizza) => pizza.price() + 2,
        }
    }

    pub fn without_extras(self) -> Self {
        match self {
            Self::ExtraSauce(pizza) | Self::ExtraToppings(pizza) => pizza.without_extras(),
            pizza => pizza,
        }
    }
}

pub fn order_price(pizzas: &[Pizza]) -> u32 {
    let mut total = match pizzas.len() {
        1 => 3,
        2 => 2,
        _ => 0,
    };
    for pizza in pizzas {
        total += pizza.price();
    }
    total
}
