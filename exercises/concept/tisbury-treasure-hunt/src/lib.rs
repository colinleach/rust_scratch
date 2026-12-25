pub fn get_coordinate(treasure: (&str, &str)) -> String {
    todo!("return the coordinate of {treasure:?}")
}

pub fn convert_coordinate(coordinate: &str) -> (&str, &str) {
    todo!("split the coordinate {coordinate} into two parts")
}

pub fn compare_entries(treasure: (&str, &str), location: (&str, (&str, &str), &str)) -> bool {
    todo!("do {treasure:?} and {location:?} have the same coordinate?")
}

pub fn combine_entries(
    treasure: (&str, &str),
    location: (&str, (&str, &str), &str),
) -> (String, String, String) {
    todo!("combine {treasure:?} and {location:?}")
}

pub fn follow_clue(steps: (i32, i32)) -> &'static str {
    todo!("say how to go {steps:?} steps to the east and to the north")
}
