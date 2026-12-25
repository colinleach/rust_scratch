use pizza_pricing::*;

#[test]
fn task_1_add_sauce() {
    let pizza = Pizza::Caprese.add_sauce();
    assert_eq!(format!("{pizza:?}"), "ExtraSauce(Caprese)");
}

#[test]
#[ignore]
fn task_1_add_toppings() {
    let pizza = Pizza::Margherita.add_toppings();
    assert_eq!(format!("{pizza:?}"), "ExtraToppings(Margherita)");
}

#[test]
#[ignore]
fn task_1_add_several_extras() {
    let pizza = Pizza::Formaggio.add_toppings().add_sauce().add_sauce();
    assert_eq!(
        format!("{pizza:?}"),
        "ExtraSauce(ExtraSauce(ExtraToppings(Formaggio)))"
    );
}

#[test]
#[ignore]
fn task_2_price_of_a_margherita() {
    assert_eq!(Pizza::Margherita.price(), 7);
}

#[test]
#[ignore]
fn task_2_price_of_a_caprese() {
    assert_eq!(Pizza::Caprese.price(), 9);
}

#[test]
#[ignore]
fn task_2_price_of_a_formaggio() {
    assert_eq!(Pizza::Formaggio.price(), 10);
}

#[test]
#[ignore]
fn task_2_price_with_extra_sauce() {
    assert_eq!(Pizza::Margherita.add_sauce().price(), 8);
}

#[test]
#[ignore]
fn task_2_price_with_extra_toppings() {
    assert_eq!(Pizza::Caprese.add_toppings().price(), 11);
}

#[test]
#[ignore]
fn task_2_price_with_several_extras() {
    assert_eq!(
        Pizza::Formaggio
            .add_toppings()
            .add_sauce()
            .add_toppings()
            .add_sauce()
            .price(),
        16
    );
}

#[test]
#[ignore]
fn task_3_nothing_to_remove() {
    assert_eq!(Pizza::Caprese.without_extras(), Pizza::Caprese);
}

#[test]
#[ignore]
fn task_3_remove_one_extra() {
    assert_eq!(
        Pizza::Margherita.add_sauce().without_extras(),
        Pizza::Margherita
    );
}

#[test]
#[ignore]
fn task_3_remove_several_extras() {
    assert_eq!(
        Pizza::Formaggio
            .add_toppings()
            .add_sauce()
            .add_toppings()
            .without_extras(),
        Pizza::Formaggio
    );
}

#[test]
#[ignore]
fn task_4_order_without_pizzas() {
    assert_eq!(order_price(&[]), 0);
}

#[test]
#[ignore]
fn task_4_order_with_one_pizza() {
    assert_eq!(order_price(&[Pizza::Caprese]), 12);
}

#[test]
#[ignore]
fn task_4_order_with_two_pizzas() {
    assert_eq!(
        order_price(&[Pizza::Margherita, Pizza::Formaggio.add_sauce()]),
        20
    );
}

#[test]
#[ignore]
fn task_4_order_with_three_pizzas() {
    assert_eq!(
        order_price(&[
            Pizza::Margherita,
            Pizza::Caprese.add_sauce(),
            Pizza::Formaggio.add_toppings()
        ]),
        29
    );
}
