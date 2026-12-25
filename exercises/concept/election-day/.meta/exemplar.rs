pub fn vote_count(counter: &u32) -> u32 {
    *counter
}

pub fn add_votes(counter: &mut u32, votes: u32) {
    *counter += votes;
}

pub fn count_ballot(ballot: &str, yes: &mut u32, no: &mut u32) {
    match ballot {
        "yes" => add_votes(yes, 1),
        "no" => add_votes(no, 1),
        _ => {}
    }
}

pub fn transfer_votes(from: &mut u32, to: &mut u32) {
    *to += *from;
    *from = 0;
}

pub fn display_result(name: &str, counter: &u32) -> String {
    format!("{name} ({counter})")
}

pub fn announce_president(name: &mut String) {
    name.push_str(", president");
}
