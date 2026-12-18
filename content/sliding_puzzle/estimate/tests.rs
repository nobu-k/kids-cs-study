#[track_caller]
fn check(board: Board, expected: usize) {
    check_equal(&format!("estimate(&{board:?})"), estimate(&board), expected);
}

fn test_the_solved_board() {
    check(GOAL, 0);
}

fn test_the_gap_does_not_count() {
    check([1, 2, 3, 4, 5, 6, 7, 0, 8], 1);
}

fn test_rows_and_columns() {
    // The 1 is two columns away, and the 3, too.
    check([3, 2, 1, 4, 5, 6, 7, 8, 0], 4);
    // The 1 is two rows away, and the 7, too.
    check([7, 2, 3, 4, 5, 6, 1, 8, 0], 4);
    // The 3 and the 4 are neighbors in the list, but not on the board.
    check([1, 2, 4, 3, 5, 6, 7, 8, 0], 6);
}

fn test_mixed_boards() {
    check([8, 1, 3, 4, 0, 2, 7, 6, 5], 10);
    check([8, 6, 7, 2, 5, 4, 3, 0, 1], 21);
}

fn main() {
    run_tests![
        test_the_solved_board,
        test_the_gap_does_not_count,
        test_rows_and_columns,
        test_mixed_boards,
    ];
}
