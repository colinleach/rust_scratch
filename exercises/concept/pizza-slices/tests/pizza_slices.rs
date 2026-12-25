use pizza_slices::*;

fn assert_size(actual: Option<f64>, expected: f64) {
    let actual = actual.expect("there should be a slice");
    assert!(
        (actual - expected).abs() < 1e-6,
        "expected {expected}, but got {actual}"
    );
}

#[test]
fn task_1_customer_chooses_a_number() {
    assert_eq!(number_of_slices(Some(6)), 6);
}

#[test]
#[ignore]
fn task_1_customer_does_not_care() {
    assert_eq!(number_of_slices(None), 8);
}

#[test]
#[ignore]
fn task_2_missing_diameter() {
    assert_eq!(slice_size(None, Some(8)), None);
}

#[test]
#[ignore]
fn task_2_missing_slices() {
    assert_eq!(slice_size(Some(16.0), None), None);
}

#[test]
#[ignore]
fn task_2_everything_missing() {
    assert_eq!(slice_size(None, None), None);
}

#[test]
#[ignore]
fn task_2_negative_diameter() {
    assert_eq!(slice_size(Some(-1.0), Some(8)), None);
}

#[test]
#[ignore]
fn task_2_no_slices() {
    assert_eq!(slice_size(Some(16.0), Some(0)), None);
}

#[test]
#[ignore]
fn task_2_size_with_twelve_slices() {
    assert_size(slice_size(Some(16.0), Some(12)), 16.755160819);
}

#[test]
#[ignore]
fn task_2_size_with_one_slice() {
    assert_size(slice_size(Some(4.0), Some(1)), 12.566370614);
}

#[test]
#[ignore]
fn task_2_size_of_a_pizza_without_size() {
    assert_size(slice_size(Some(0.0), Some(8)), 0.0);
}

#[test]
#[ignore]
fn task_3_describe_a_slice() {
    assert_eq!(
        describe_slice(Some(16.7551)),
        "a slice of 16.8 square centimeters"
    );
}

#[test]
#[ignore]
fn task_3_describe_a_missing_slice() {
    assert_eq!(describe_slice(None), "no slice");
}

#[test]
#[ignore]
fn task_4_slice_a_is_bigger() {
    assert_eq!(bigger_slice(Some(13.1), Some(12.8)), "Slice A is bigger");
}

#[test]
#[ignore]
fn task_4_slice_b_is_bigger() {
    assert_eq!(bigger_slice(Some(13.1), Some(14.1)), "Slice B is bigger");
}

#[test]
#[ignore]
fn task_4_equal_slices() {
    assert_eq!(
        bigger_slice(Some(13.1), Some(13.1)),
        "Neither slice is bigger"
    );
}

#[test]
#[ignore]
fn task_4_only_slice_a() {
    assert_eq!(bigger_slice(Some(0.0), None), "Slice A is bigger");
}

#[test]
#[ignore]
fn task_4_only_slice_b() {
    assert_eq!(bigger_slice(None, Some(0.0)), "Slice B is bigger");
}

#[test]
#[ignore]
fn task_4_no_slices() {
    assert_eq!(bigger_slice(None, None), "Neither slice is bigger");
}

#[test]
#[ignore]
fn task_5_order_with_a_coupon() {
    assert_eq!(coupon_code("one margherita #SAVE10"), Some("SAVE10"));
}

#[test]
#[ignore]
fn task_5_order_without_a_coupon() {
    assert_eq!(coupon_code("two marinara, extra garlic"), None);
}

#[test]
#[ignore]
fn task_5_order_with_an_empty_coupon() {
    assert_eq!(coupon_code("one calzone #"), None);
}

#[test]
#[ignore]
fn task_5_order_with_nothing_but_a_coupon() {
    assert_eq!(coupon_code("#FREE"), Some("FREE"));
}
