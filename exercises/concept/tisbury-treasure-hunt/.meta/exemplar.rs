pub fn get_coordinate(treasure: (&str, &str)) -> String {
    let (_, coordinate) = treasure;
    coordinate.to_string()
}

pub fn convert_coordinate(coordinate: &str) -> (&str, &str) {
    (&coordinate[..1], &coordinate[1..])
}

pub fn compare_entries(treasure: (&str, &str), location: (&str, (&str, &str), &str)) -> bool {
    convert_coordinate(treasure.1) == location.1
}

pub fn combine_entries(
    treasure: (&str, &str),
    location: (&str, (&str, &str), &str),
) -> (String, String, String) {
    if compare_entries(treasure, location) {
        let (place, _, quadrant) = location;
        (
            treasure.0.to_string(),
            place.to_string(),
            quadrant.to_string(),
        )
    } else {
        (String::new(), String::new(), String::new())
    }
}

pub fn follow_clue(steps: (i32, i32)) -> &'static str {
    match steps {
        (0, 0) => "Dig here",
        (_, 0) => "Follow the beach",
        (0, _) => "Follow the river",
        _ => "Cross the hills",
    }
}
