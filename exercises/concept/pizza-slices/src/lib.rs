pub fn number_of_slices(order: Option<u32>) -> u32 {
    todo!("return the number of slices for {order:?}")
}

pub fn slice_size(diameter: Option<f64>, slices: Option<u32>) -> Option<f64> {
    todo!("return the size of a slice for diameter {diameter:?} and {slices:?} slices")
}

pub fn describe_slice(size: Option<f64>) -> String {
    todo!("describe a slice of size {size:?}")
}

pub fn bigger_slice(a: Option<f64>, b: Option<f64>) -> &'static str {
    todo!("compare the slices {a:?} and {b:?}")
}

pub fn coupon_code(order: &str) -> Option<&str> {
    todo!("find the coupon code in {order:?}")
}
