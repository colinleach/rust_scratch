use go::*;

fn new_game() -> Game {
    Game {
        size: 9,
        stones: Vec::new(),
        ko: None,
    }
}

#[test]
fn task_1_parse_a_point() {
    assert_eq!(parse_point("4,7"), Ok(Point { column: 4, row: 7 }));
}

#[test]
#[ignore]
fn task_1_parse_a_point_off_the_board() {
    assert_eq!(parse_point("40,0"), Ok(Point { column: 40, row: 0 }));
}

#[test]
#[ignore]
fn task_1_parse_a_point_without_a_comma() {
    assert_eq!(parse_point("47"), Err(MoveError::BadFormat));
}

#[test]
#[ignore]
fn task_1_parse_an_empty_text() {
    assert_eq!(parse_point(""), Err(MoveError::BadFormat));
}

#[test]
#[ignore]
fn task_1_parse_a_point_with_a_bad_column() {
    assert_eq!(parse_point("D,7"), Err(MoveError::NotANumber));
}

#[test]
#[ignore]
fn task_1_parse_a_point_with_a_bad_row() {
    assert_eq!(parse_point("4,"), Err(MoveError::NotANumber));
}

#[test]
#[ignore]
fn task_2_first_point_is_on_the_board() {
    assert_eq!(
        new_game().check_on_board(&Point { column: 1, row: 1 }),
        Ok(())
    );
}

#[test]
#[ignore]
fn task_2_last_point_is_on_the_board() {
    assert_eq!(
        new_game().check_on_board(&Point { column: 9, row: 9 }),
        Ok(())
    );
}

#[test]
#[ignore]
fn task_2_column_off_the_board() {
    assert_eq!(
        new_game().check_on_board(&Point { column: 10, row: 3 }),
        Err(MoveError::OffTheBoard)
    );
}

#[test]
#[ignore]
fn task_2_row_off_the_board() {
    assert_eq!(
        new_game().check_on_board(&Point { column: 3, row: 0 }),
        Err(MoveError::OffTheBoard)
    );
}

#[test]
#[ignore]
fn task_2_point_on_an_empty_board_is_free() {
    assert_eq!(new_game().check_free(&Point { column: 3, row: 4 }), Ok(()));
}

#[test]
#[ignore]
fn task_2_point_with_a_stone_is_occupied() {
    let mut game = new_game();
    game.stones.push(Point { column: 3, row: 4 });
    assert_eq!(
        game.check_free(&Point { column: 3, row: 4 }),
        Err(MoveError::Occupied)
    );
    assert_eq!(game.check_free(&Point { column: 4, row: 3 }), Ok(()));
}

#[test]
#[ignore]
fn task_2_point_with_a_ko() {
    let mut game = new_game();
    game.ko = Some(Point { column: 5, row: 5 });
    assert_eq!(
        game.check_free(&Point { column: 5, row: 5 }),
        Err(MoveError::Ko)
    );
    assert_eq!(game.check_free(&Point { column: 5, row: 6 }), Ok(()));
}

#[test]
#[ignore]
fn task_3_play_a_move() {
    let mut game = new_game();
    assert_eq!(game.play("4,7"), Ok(()));
    assert_eq!(game.stones, [Point { column: 4, row: 7 }]);
}

#[test]
#[ignore]
fn task_3_play_ends_the_ko() {
    let mut game = new_game();
    game.ko = Some(Point { column: 5, row: 5 });
    assert_eq!(game.play("4,7"), Ok(()));
    assert_eq!(game.ko, None);
    assert_eq!(game.play("5,5"), Ok(()));
}

#[test]
#[ignore]
fn task_3_play_a_bad_text() {
    let mut game = new_game();
    assert_eq!(game.play("pass"), Err(MoveError::BadFormat));
    assert_eq!(game.play("a,b"), Err(MoveError::NotANumber));
}

#[test]
#[ignore]
fn task_3_play_off_the_board() {
    let mut game = new_game();
    assert_eq!(game.play("4,10"), Err(MoveError::OffTheBoard));
}

#[test]
#[ignore]
fn task_3_play_an_occupied_point() {
    let mut game = new_game();
    assert_eq!(game.play("4,7"), Ok(()));
    assert_eq!(game.play("4,7"), Err(MoveError::Occupied));
}

#[test]
#[ignore]
fn task_3_a_bad_move_changes_nothing() {
    let mut game = new_game();
    game.ko = Some(Point { column: 5, row: 5 });
    let before = game.clone();
    assert_eq!(game.play("5,5"), Err(MoveError::Ko));
    assert_eq!(game, before);
}

#[test]
#[ignore]
fn task_4_play_no_moves() {
    assert_eq!(new_game().play_all(&[]), Ok(0));
}

#[test]
#[ignore]
fn task_4_play_several_moves() {
    assert_eq!(new_game().play_all(&["4,7", "5,5", "1,9"]), Ok(3));
}

#[test]
#[ignore]
fn task_4_stop_at_the_first_bad_move() {
    let mut game = new_game();
    assert_eq!(
        game.play_all(&["4,7", "4,7", "x,y", "5,5"]),
        Err(MoveError::Occupied)
    );
    assert_eq!(game.stones, [Point { column: 4, row: 7 }]);
}

#[test]
#[ignore]
fn task_5_last_row_of_an_empty_board() {
    assert_eq!(new_game().last_row(), None);
}

#[test]
#[ignore]
fn task_5_last_row_after_two_moves() {
    let mut game = new_game();
    game.stones.push(Point { column: 4, row: 7 });
    game.stones.push(Point { column: 5, row: 2 });
    assert_eq!(game.last_row(), Some(2));
}
