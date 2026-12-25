use party_robot::*;

#[test]
fn task_1_welcome_christiane() {
    assert_eq!(welcome("Christiane"), "Welcome to my party, Christiane!");
}

#[test]
#[ignore]
fn task_1_welcome_a_name_with_two_parts() {
    assert_eq!(welcome("Xuân Jing"), "Welcome to my party, Xuân Jing!");
}

#[test]
#[ignore]
fn task_2_birthday_of_frank() {
    assert_eq!(
        happy_birthday("Frank", 58),
        "Happy birthday Frank! You are now 58 years old!"
    );
}

#[test]
#[ignore]
fn task_2_birthday_of_a_very_old_guest() {
    assert_eq!(
        happy_birthday("Methuselah", 969),
        "Happy birthday Methuselah! You are now 969 years old!"
    );
}

#[test]
#[ignore]
fn task_3_guest_line_with_a_short_name() {
    assert_eq!(guest_line("Frank", 27), "Frank       |  27");
}

#[test]
#[ignore]
fn task_3_guest_line_with_a_long_name() {
    assert_eq!(guest_line("Christiane B", 1234), "Christiane B|1234");
}

#[test]
#[ignore]
fn task_3_guest_line_with_letters_that_are_not_english() {
    assert_eq!(guest_line("Zoë", 3), "Zoë         |   3");
}

#[test]
#[ignore]
fn task_4_directions_for_christiane() {
    assert_eq!(
        assign_table("Christiane", 27, "Frank", "on the left", 23.7834298),
        "Welcome to my party, Christiane!\nYou have been assigned to table 027. Your table is on the left, exactly 23.8 meters from here.\nYou will be sitting next to Frank."
    );
}

#[test]
#[ignore]
fn task_4_directions_with_a_whole_distance() {
    assert_eq!(
        assign_table("Chihiro", 5, "Akachi Chikondi", "straight ahead", 100.0),
        "Welcome to my party, Chihiro!\nYou have been assigned to table 005. Your table is straight ahead, exactly 100.0 meters from here.\nYou will be sitting next to Akachi Chikondi."
    );
}

#[test]
#[ignore]
fn task_4_directions_with_a_large_table_number() {
    assert_eq!(
        assign_table("Paula", 1012, "Chihiro", "on the right", 9.24),
        "Welcome to my party, Paula!\nYou have been assigned to table 1012. Your table is on the right, exactly 9.2 meters from here.\nYou will be sitting next to Chihiro."
    );
}
