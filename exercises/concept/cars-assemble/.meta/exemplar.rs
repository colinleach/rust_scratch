const CARS_PER_HOUR: u32 = 221;

pub fn success_rate(speed: u32) -> f64 {
    if speed == 0 {
        0.0
    } else if speed <= 4 {
        1.0
    } else if speed <= 8 {
        0.9
    } else if speed == 9 {
        0.8
    } else {
        0.77
    }
}

pub fn production_rate_per_hour(speed: u32) -> f64 {
    (speed * CARS_PER_HOUR) as f64 * success_rate(speed)
}

pub fn working_items_per_minute(speed: u32) -> u32 {
    (production_rate_per_hour(speed) / 60.0) as u32
}
