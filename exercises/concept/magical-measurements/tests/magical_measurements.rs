use magical_measurements::*;

#[test]
fn task_1_a_small_number_to_unsigned() {
    assert_eq!(to_unsigned(42), Some(42));
}

#[test]
#[ignore]
fn task_1_the_largest_number_to_unsigned() {
    assert_eq!(to_unsigned(65_535), Some(65_535));
}

#[test]
#[ignore]
fn task_1_a_negative_number_to_unsigned() {
    assert_eq!(to_unsigned(-42), None);
}

#[test]
#[ignore]
fn task_1_a_large_number_to_unsigned() {
    assert_eq!(to_unsigned(65_536), None);
}

#[test]
#[ignore]
fn task_1_a_number_to_signed() {
    assert_eq!(to_signed(42), 42);
}

#[test]
#[ignore]
fn task_1_the_largest_number_to_signed() {
    assert_eq!(to_signed(65_535), 65_535);
}

#[test]
#[ignore]
fn task_2_elixir_from_essence() {
    assert_eq!(
        Elixir::from(Essence { potency: 100 }),
        Elixir { strength: 300 }
    );
}

#[test]
#[ignore]
fn task_2_strong_essence_into_elixir() {
    let elixir: Elixir = Essence { potency: 60_000 }.into();
    assert_eq!(elixir, Elixir { strength: 180_000 });
}

#[test]
#[ignore]
fn task_3_essence_from_a_number() {
    assert_eq!(Essence::try_from(250), Ok(Essence { potency: 250 }));
}

#[test]
#[ignore]
fn task_3_essence_from_zero() {
    assert_eq!(Essence::try_from(0), Ok(Essence { potency: 0 }));
}

#[test]
#[ignore]
fn task_3_essence_from_a_negative_number() {
    assert_eq!(Essence::try_from(-1), Err(MeasurementError::Negative));
}

#[test]
#[ignore]
fn task_3_essence_from_a_large_number() {
    assert_eq!(Essence::try_from(70_000), Err(MeasurementError::TooStrong));
}

#[test]
#[ignore]
fn task_4_essence_from_a_label() {
    assert_eq!("250 drops".parse::<Essence>(), Ok(Essence { potency: 250 }));
}

#[test]
#[ignore]
fn task_4_label_without_drops() {
    assert_eq!("250".parse::<Essence>(), Err(MeasurementError::BadLabel));
}

#[test]
#[ignore]
fn task_4_label_without_a_space() {
    assert_eq!(
        "250drops".parse::<Essence>(),
        Err(MeasurementError::BadLabel)
    );
}

#[test]
#[ignore]
fn task_4_label_without_a_number() {
    assert_eq!(
        "some drops".parse::<Essence>(),
        Err(MeasurementError::BadLabel)
    );
}

#[test]
#[ignore]
fn task_4_label_with_a_negative_number() {
    assert_eq!(
        "-5 drops".parse::<Essence>(),
        Err(MeasurementError::Negative)
    );
}

#[test]
#[ignore]
fn task_4_label_with_a_large_number() {
    assert_eq!(
        "99999 drops".parse::<Essence>(),
        Err(MeasurementError::TooStrong)
    );
}

#[test]
#[ignore]
fn task_5_show_an_elixir() {
    assert_eq!(
        Elixir { strength: 300 }.to_string(),
        "elixir of strength 300"
    );
}

#[test]
#[ignore]
fn task_5_show_an_elixir_in_a_text() {
    assert_eq!(
        format!("<{}>", Elixir { strength: 0 }),
        "<elixir of strength 0>"
    );
}

#[test]
#[ignore]
fn task_6_brew() {
    assert_eq!(
        brew("100 drops"),
        Ok("You have brewed an elixir of strength 300.".to_string())
    );
}

#[test]
#[ignore]
fn task_6_brew_from_a_bad_label() {
    assert_eq!(brew("a pinch"), Err(MeasurementError::BadLabel));
}

#[test]
#[ignore]
fn task_6_brew_from_a_large_number() {
    assert_eq!(brew("70000 drops"), Err(MeasurementError::TooStrong));
}
