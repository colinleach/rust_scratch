use valentines_day::*;

#[test]
fn task_1_answer_yes() {
    assert_eq!(format!("{:?}", read_answer("yes")), "Yes");
}

#[test]
#[ignore]
fn task_1_answer_no() {
    assert_eq!(format!("{:?}", read_answer("no")), "No");
}

#[test]
#[ignore]
fn task_1_other_answers() {
    assert_eq!(format!("{:?}", read_answer("maybe")), "Maybe");
    assert_eq!(format!("{:?}", read_answer("let me think")), "Maybe");
}

#[test]
#[ignore]
fn task_2_rate_a_board_game() {
    assert_eq!(rate_activity(&Activity::BoardGame), read_answer("no"));
}

#[test]
#[ignore]
fn task_2_rate_chilling_out() {
    assert_eq!(rate_activity(&Activity::Chill), read_answer("no"));
}

#[test]
#[ignore]
fn task_2_rate_a_romantic_movie() {
    assert_eq!(
        rate_activity(&Activity::Movie(Genre::Romance)),
        read_answer("yes")
    );
}

#[test]
#[ignore]
fn task_2_rate_other_movies() {
    assert_eq!(
        rate_activity(&Activity::Movie(Genre::Crime)),
        read_answer("no")
    );
    assert_eq!(
        rate_activity(&Activity::Movie(Genre::Horror)),
        read_answer("no")
    );
    assert_eq!(
        rate_activity(&Activity::Movie(Genre::Thriller)),
        read_answer("no")
    );
}

#[test]
#[ignore]
fn task_2_rate_a_korean_restaurant() {
    assert_eq!(
        rate_activity(&Activity::Restaurant(Cuisine::Korean)),
        read_answer("yes")
    );
}

#[test]
#[ignore]
fn task_2_rate_a_turkish_restaurant() {
    assert_eq!(
        rate_activity(&Activity::Restaurant(Cuisine::Turkish)),
        read_answer("maybe")
    );
}

#[test]
#[ignore]
fn task_2_rate_short_walks() {
    assert_eq!(rate_activity(&Activity::Walk(1)), read_answer("yes"));
    assert_eq!(rate_activity(&Activity::Walk(2)), read_answer("yes"));
}

#[test]
#[ignore]
fn task_2_rate_medium_walks() {
    assert_eq!(rate_activity(&Activity::Walk(3)), read_answer("maybe"));
    assert_eq!(rate_activity(&Activity::Walk(4)), read_answer("maybe"));
}

#[test]
#[ignore]
fn task_2_rate_long_walks() {
    assert_eq!(rate_activity(&Activity::Walk(5)), read_answer("no"));
    assert_eq!(rate_activity(&Activity::Walk(12)), read_answer("no"));
}

#[test]
#[ignore]
fn task_3_invitation_to_a_board_game() {
    assert_eq!(
        write_invitation(&Activity::BoardGame),
        "Shall we play a board game?"
    );
}

#[test]
#[ignore]
fn task_3_invitation_to_chill_out() {
    assert_eq!(write_invitation(&Activity::Chill), "Shall we chill out?");
}

#[test]
#[ignore]
fn task_3_invitation_to_a_movie() {
    assert_eq!(
        write_invitation(&Activity::Movie(Genre::Thriller)),
        "Shall we watch a movie (Thriller)?"
    );
}

#[test]
#[ignore]
fn task_3_invitation_to_a_restaurant() {
    assert_eq!(
        write_invitation(&Activity::Restaurant(Cuisine::Korean)),
        "Shall we go to a Korean restaurant?"
    );
}

#[test]
#[ignore]
fn task_3_invitation_to_a_walk() {
    assert_eq!(write_invitation(&Activity::Walk(7)), "Shall we walk 7 km?");
}

#[test]
#[ignore]
fn task_4_easier_walk() {
    assert_eq!(make_easier(Activity::Walk(8)), Activity::Walk(4));
}

#[test]
#[ignore]
fn task_4_easier_walk_of_an_odd_distance() {
    assert_eq!(make_easier(Activity::Walk(5)), Activity::Walk(2));
}

#[test]
#[ignore]
fn task_4_easier_horror_movie() {
    assert_eq!(
        make_easier(Activity::Movie(Genre::Horror)),
        Activity::Movie(Genre::Crime)
    );
}

#[test]
#[ignore]
fn task_4_another_movie_stays() {
    assert_eq!(
        make_easier(Activity::Movie(Genre::Romance)),
        Activity::Movie(Genre::Romance)
    );
}

#[test]
#[ignore]
fn task_4_a_board_game_stays() {
    assert_eq!(make_easier(Activity::BoardGame), Activity::BoardGame);
}

#[test]
#[ignore]
fn task_4_chilling_stays() {
    assert_eq!(make_easier(Activity::Chill), Activity::Chill);
}

#[test]
#[ignore]
fn task_4_a_restaurant_stays() {
    assert_eq!(
        make_easier(Activity::Restaurant(Cuisine::Turkish)),
        Activity::Restaurant(Cuisine::Turkish)
    );
}
