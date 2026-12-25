use bandwagoner::*;

fn coach(name: &str, former_player: bool) -> Coach {
    Coach {
        name: name.to_string(),
        former_player,
    }
}

#[test]
fn task_1_stats_of_a_good_team() {
    let stats = create_stats(58, 24);
    assert_eq!(format!("{stats:?}"), "Stats { wins: 58, losses: 24 }");
}

#[test]
#[ignore]
fn task_1_stats_of_a_new_team() {
    let stats = create_stats(0, 0);
    assert_eq!(format!("{stats:?}"), "Stats { wins: 0, losses: 0 }");
}

#[test]
#[ignore]
fn task_2_games_of_a_season() {
    assert_eq!(games_played(&create_stats(58, 24)), 82);
}

#[test]
#[ignore]
fn task_2_games_of_a_new_team() {
    assert_eq!(games_played(&create_stats(0, 0)), 0);
}

#[test]
#[ignore]
fn task_3_create_a_team() {
    let team = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    assert_eq!(team.name, "Indiana Pacers");
    assert_eq!(team.coach, coach("Larry Bird", true));
    assert_eq!(team.stats, create_stats(58, 24));
}

#[test]
#[ignore]
fn task_4_replace_the_coach() {
    let team = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    let team = replace_coach(team, coach("Isiah Thomas", true));
    assert_eq!(team.name, "Indiana Pacers");
    assert_eq!(team.coach, coach("Isiah Thomas", true));
    assert_eq!(team.stats, create_stats(58, 24));
}

#[test]
#[ignore]
fn task_5_same_team() {
    let first = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    let second = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    assert!(is_same_team(&first, &second));
}

#[test]
#[ignore]
fn task_5_same_team_with_another_coach() {
    let first = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    let second = create_team(
        "Indiana Pacers",
        coach("Isiah Thomas", true),
        create_stats(58, 24),
    );
    assert!(!is_same_team(&first, &second));
}

#[test]
#[ignore]
fn task_5_same_team_with_other_stats() {
    let first = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    let second = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(41, 41),
    );
    assert!(!is_same_team(&first, &second));
}

#[test]
#[ignore]
fn task_5_other_team_with_the_same_coach_and_stats() {
    let first = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    let second = create_team(
        "Boston Celtics",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    assert!(!is_same_team(&first, &second));
}

#[test]
#[ignore]
fn task_6_record_a_win() {
    let mut team = create_team(
        "Denver Nuggets",
        coach("Bill Hanzlik", true),
        create_stats(11, 71),
    );
    record_win(&mut team);
    assert_eq!(team.stats, create_stats(12, 71));
}

#[test]
#[ignore]
fn task_6_record_two_wins() {
    let mut team = create_team(
        "Denver Nuggets",
        coach("Bill Hanzlik", true),
        create_stats(0, 3),
    );
    record_win(&mut team);
    record_win(&mut team);
    assert_eq!(team.stats, create_stats(2, 3));
    assert_eq!(team.name, "Denver Nuggets");
}

#[test]
#[ignore]
fn task_7_root_for_a_favorite_coach() {
    let team = create_team(
        "San Antonio Spurs",
        coach("Gregg Popovich", false),
        create_stats(56, 26),
    );
    assert!(root_for_team(&team));
}

#[test]
#[ignore]
fn task_7_root_for_a_former_player() {
    let team = create_team(
        "Indiana Pacers",
        coach("Larry Bird", true),
        create_stats(58, 24),
    );
    assert!(root_for_team(&team));
}

#[test]
#[ignore]
fn task_7_root_for_a_favorite_team() {
    let team = create_team(
        "Chicago Bulls",
        coach("Tim Floyd", false),
        create_stats(50, 32),
    );
    assert!(root_for_team(&team));
}

#[test]
#[ignore]
fn task_7_root_for_a_team_with_60_wins() {
    let team = create_team(
        "LA Lakers",
        coach("Del Harris", false),
        create_stats(60, 22),
    );
    assert!(root_for_team(&team));
}

#[test]
#[ignore]
fn task_7_root_for_the_underdog() {
    let team = create_team(
        "Toronto Raptors",
        coach("Butch Carter", false),
        create_stats(23, 27),
    );
    assert!(root_for_team(&team));
}

#[test]
#[ignore]
fn task_7_do_not_root_for_an_average_team() {
    let team = create_team(
        "Miami Heat",
        coach("Stan Van Gundy", false),
        create_stats(41, 41),
    );
    assert!(!root_for_team(&team));
}
