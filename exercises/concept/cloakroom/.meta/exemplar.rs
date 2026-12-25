pub fn hand_in(coat: String, hook: u32) -> (u32, (u32, String)) {
    (hook, (hook, coat))
}

pub fn collect(entry: (u32, String)) -> String {
    let (_, coat) = entry;
    coat
}

pub fn swap_coats(left: (u32, String), right: (u32, String)) -> ((u32, String), (u32, String)) {
    let (left_hook, left_coat) = left;
    let (right_hook, right_coat) = right;
    ((left_hook, right_coat), (right_hook, left_coat))
}

pub fn write_notice(coat: String) -> (String, String) {
    let notice = format!("Found: {coat}");
    (coat, notice)
}

pub fn make_twin(coat: String) -> (String, String) {
    let twin = coat.clone();
    (coat, twin)
}
