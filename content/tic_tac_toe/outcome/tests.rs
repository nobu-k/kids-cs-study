#[track_caller]
fn check(board: &str, expected: i32) {
    let what = format!("outcome({board})");
    check_equal(&what, outcome(&board_of(board)), expected);
}

fn test_the_game_is_over() {
    check("XXXOO....", 1);
    check("XX.OOOX..", -1);
    check("XOXXOOOXX", 0);
}

fn test_x_wins_with_the_next_move() {
    check("XX.OO....", 1);
}

fn test_o_wins_with_the_next_move() {
    check("XX.OO.X..", -1);
}

fn test_o_can_prevent_it() {
    check("XX..O....", 0);
}

fn test_a_trap() {
    // X can attack in two places at once. O can stop only one of them.
    check("X.X.O.O..", 1);
    check("X.O.O.X..", 1);
    check("XO.......", 1);
}

fn test_nobody_wins_without_a_mistake() {
    check("X...O....", 0);
}

fn main() {
    run_tests![
        test_the_game_is_over,
        test_x_wins_with_the_next_move,
        test_o_wins_with_the_next_move,
        test_o_can_prevent_it,
        test_a_trap,
        test_nobody_wins_without_a_mistake,
    ];
}
