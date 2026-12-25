use poetry_club::*;

const POEM: &str = "Rain on the roof\nUnder a silver moon\nSleep will not come\nTo me so soon";

#[test]
fn task_1_first_line_of_a_poem() {
    assert_eq!(first_line(POEM), "Rain on the roof");
}

#[test]
#[ignore]
fn task_1_first_line_of_a_single_line() {
    assert_eq!(first_line("No more words"), "No more words");
}

#[test]
#[ignore]
fn task_1_first_line_of_nothing() {
    assert_eq!(first_line(""), "");
}

#[test]
#[ignore]
fn task_2_first_line_is_longer() {
    assert_eq!(
        longer_line("Under a silver moon", "To me so soon"),
        "Under a silver moon"
    );
}

#[test]
#[ignore]
fn task_2_second_line_is_longer() {
    assert_eq!(
        longer_line("To me so soon", "Sleep will not come"),
        "Sleep will not come"
    );
}

#[test]
#[ignore]
fn task_2_equally_long_lines() {
    assert_eq!(longer_line("one", "two"), "one");
}

#[test]
#[ignore]
fn task_3_find_a_word() {
    assert_eq!(find_line(POEM, "silver"), Some("Under a silver moon"));
}

#[test]
#[ignore]
fn task_3_find_the_first_of_several_lines() {
    assert_eq!(find_line(POEM, "oo"), Some("Rain on the roof"));
}

#[test]
#[ignore]
fn task_3_find_nothing() {
    assert_eq!(find_line(POEM, "sun"), None);
}

#[test]
#[ignore]
fn task_3_the_line_outlives_the_word() {
    let line = {
        let word = "come".to_string();
        find_line(POEM, &word)
    };
    assert_eq!(line, Some("Sleep will not come"));
}

#[test]
#[ignore]
fn task_4_couplet_from_a_poem() {
    assert_eq!(
        Couplet::from_poem(POEM),
        Some(Couplet {
            first: "Rain on the roof",
            second: "Under a silver moon"
        })
    );
}

#[test]
#[ignore]
fn task_4_couplet_from_a_single_line() {
    assert_eq!(Couplet::from_poem("No more words"), None);
}

#[test]
#[ignore]
fn task_4_couplet_from_nothing() {
    assert_eq!(Couplet::from_poem(""), None);
}

#[test]
#[ignore]
fn task_4_last_word_of_a_line_with_only_spaces() {
    assert_eq!(
        Couplet {
            first: "Silence",
            second: "   "
        }
        .last_word(),
        ""
    );
}

#[test]
#[ignore]
fn task_4_last_word_of_an_empty_line() {
    assert_eq!(
        Couplet {
            first: "Silence",
            second: ""
        }
        .last_word(),
        ""
    );
}

#[test]
#[ignore]
fn task_4_the_word_outlives_the_couplet() {
    let poem = POEM.to_string();
    let word = {
        let couplet = Couplet::from_poem(&poem).unwrap();
        couplet.last_word()
    };
    assert_eq!(word, "moon");
}

#[test]
#[ignore]
fn task_5_back_door_words() {
    assert_eq!(back_door_words(POEM), ["roof", "moon", "come", "soon"]);
}

#[test]
#[ignore]
fn task_5_back_door_words_with_spaces_and_empty_lines() {
    assert_eq!(
        back_door_words("Hush now  \n\n  Good night "),
        ["now", "night"]
    );
}

#[test]
#[ignore]
fn task_5_back_door_words_of_nothing() {
    assert_eq!(back_door_words("").len(), 0);
}
