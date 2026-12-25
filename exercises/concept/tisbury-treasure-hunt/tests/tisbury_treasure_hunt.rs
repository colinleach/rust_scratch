use tisbury_treasure_hunt::*;

#[test]
fn task_1_coordinate_of_the_tooth() {
    assert_eq!(get_coordinate(("Scrimshaw Whale's Tooth", "2A")), "2A");
}

#[test]
#[ignore]
fn task_1_coordinate_of_the_spyglass() {
    assert_eq!(get_coordinate(("Brass Spyglass", "4B")), "4B");
}

#[test]
#[ignore]
fn task_2_convert_2a() {
    assert_eq!(convert_coordinate("2A"), ("2", "A"));
}

#[test]
#[ignore]
fn task_2_convert_8c() {
    assert_eq!(convert_coordinate("8C"), ("8", "C"));
}

#[test]
#[ignore]
fn task_3_same_coordinate() {
    assert!(compare_entries(
        ("Scrimshaw Whale's Tooth", "2A"),
        ("Deserted Docks", ("2", "A"), "Blue")
    ));
}

#[test]
#[ignore]
fn task_3_same_letter_only() {
    assert!(!compare_entries(
        ("Model Ship in Large Bottle", "8A"),
        ("Deserted Docks", ("2", "A"), "Blue")
    ));
}

#[test]
#[ignore]
fn task_3_same_number_only() {
    assert!(!compare_entries(
        ("Angry Monkey Figurine", "2B"),
        ("Deserted Docks", ("2", "A"), "Blue")
    ));
}

#[test]
#[ignore]
fn task_4_combine_matching_entries() {
    let treasure = ("Brass Spyglass", "4B");
    let location = ("Abandoned Lighthouse", ("4", "B"), "Blue");
    let (found, place, quadrant) = combine_entries(treasure, location);
    assert_eq!(found, "Brass Spyglass");
    assert_eq!(place, "Abandoned Lighthouse");
    assert_eq!(quadrant, "Blue");
}

#[test]
#[ignore]
fn task_4_combine_entries_that_do_not_match() {
    let treasure = ("Scrimshaw Whale's Tooth", "2A");
    let location = ("Abandoned Lighthouse", ("4", "B"), "Blue");
    let (found, place, quadrant) = combine_entries(treasure, location);
    assert_eq!(found, "");
    assert_eq!(place, "");
    assert_eq!(quadrant, "");
}

#[test]
#[ignore]
fn task_5_no_steps() {
    assert_eq!(follow_clue((0, 0)), "Dig here");
}

#[test]
#[ignore]
fn task_5_steps_to_the_east() {
    assert_eq!(follow_clue((12, 0)), "Follow the beach");
}

#[test]
#[ignore]
fn task_5_steps_to_the_west() {
    assert_eq!(follow_clue((-3, 0)), "Follow the beach");
}

#[test]
#[ignore]
fn task_5_steps_to_the_north() {
    assert_eq!(follow_clue((0, 7)), "Follow the river");
}

#[test]
#[ignore]
fn task_5_steps_to_the_south() {
    assert_eq!(follow_clue((0, -7)), "Follow the river");
}

#[test]
#[ignore]
fn task_5_steps_to_the_east_and_south() {
    assert_eq!(follow_clue((4, -2)), "Cross the hills");
}
