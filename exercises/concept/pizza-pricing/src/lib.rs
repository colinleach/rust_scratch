#[derive(Debug, Clone, PartialEq)]
pub enum Pizza {
    Margherita,
    Caprese,
    Formaggio,
    // TODO: add the variants `ExtraSauce` and `ExtraToppings`
}

impl Pizza {
    pub fn add_sauce(self) -> Self {
        todo!("return the pizza with extra sauce")
    }

    pub fn add_toppings(self) -> Self {
        todo!("return the pizza with extra toppings")
    }

    pub fn price(&self) -> u32 {
        todo!("return the price of the pizza")
    }

    pub fn without_extras(self) -> Self {
        todo!("return the pizza without its extras")
    }
}

pub fn order_price(pizzas: &[Pizza]) -> u32 {
    todo!("return the price of {pizzas:?}")
}
