#[track_caller]
fn check(board: Board, expected: bool) {
    let what = format!("can_be_solved(&{board:?})");
    check_equal(&what, can_be_solved(&board), expected);
}

fn test_the_solved_board() {
    check(GOAL, true);
}

fn test_two_tiles_exchanged() {
    check([1, 2, 3, 4, 5, 6, 8, 7, 0], false);
    check([2, 1, 3, 4, 5, 6, 7, 8, 0], false);
}

fn test_the_gap_does_not_count() {
    // These boards are one, two and three moves away from the solved one.
    check([1, 2, 3, 4, 5, 6, 7, 0, 8], true);
    check([1, 2, 3, 4, 5, 6, 0, 7, 8], true);
    check([1, 2, 3, 0, 5, 6, 4, 7, 8], true);
}

fn test_mixed_boards() {
    check([8, 1, 3, 4, 0, 2, 7, 6, 5], true);
    check([1, 8, 3, 4, 0, 2, 7, 6, 5], false);
    check([7, 2, 4, 5, 0, 6, 8, 3, 1], true);
    check([7, 2, 4, 5, 0, 6, 8, 1, 3], false);
}

fn main() {
    run_tests![
        test_the_solved_board,
        test_two_tiles_exchanged,
        test_the_gap_does_not_count,
        test_mixed_boards,
    ];
}
