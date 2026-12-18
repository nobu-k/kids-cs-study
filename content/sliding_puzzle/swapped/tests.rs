fn test_neighboring_positions() {
    let expected = [1, 2, 3, 4, 5, 6, 7, 0, 8];
    check_equal("swapped(&GOAL, 7, 8)", swapped(&GOAL, 7, 8), expected);
}

fn test_distant_positions() {
    let expected = [0, 2, 3, 4, 5, 6, 7, 8, 1];
    check_equal("swapped(&GOAL, 0, 8)", swapped(&GOAL, 0, 8), expected);
}

fn test_twice_is_the_same_board() {
    let board = swapped(&swapped(&GOAL, 2, 5), 2, 5);
    check_equal("the board after exchanging twice", board, GOAL);
}

fn main() {
    run_tests![
        test_neighboring_positions,
        test_distant_positions,
        test_twice_is_the_same_board,
    ];
}
