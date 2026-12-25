use std::f64::consts::PI;

pub fn number_of_slices(order: Option<u32>) -> u32 {
    order.unwrap_or(8)
}

pub fn slice_size(diameter: Option<f64>, slices: Option<u32>) -> Option<f64> {
    let (Some(diameter), Some(slices)) = (diameter, slices) else {
        return None;
    };
    if diameter < 0.0 || slices == 0 {
        return None;
    }
    let radius = diameter / 2.0;
    Some(PI * radius * radius / slices as f64)
}

pub fn describe_slice(size: Option<f64>) -> String {
    match size {
        Some(size) => format!("a slice of {size:.1} square centimeters"),
        None => "no slice".to_string(),
    }
}

pub fn bigger_slice(a: Option<f64>, b: Option<f64>) -> &'static str {
    match (a, b) {
        (Some(a), Some(b)) if a > b => "Slice A is bigger",
        (Some(a), Some(b)) if a < b => "Slice B is bigger",
        (Some(_), None) => "Slice A is bigger",
        (None, Some(_)) => "Slice B is bigger",
        _ => "Neither slice is bigger",
    }
}

pub fn coupon_code(order: &str) -> Option<&str> {
    match order.find('#') {
        Some(position) if position + 1 < order.len() => Some(&order[position + 1..]),
        _ => None,
    }
}
