fn test_the_empty_board() {
    let mut memory = HashMap::new();
    let empty = board_of(".........");
    let result = outcome_with_memory(&empty, &mut memory);
    check_equal("the outcome of the empty board", result, 0);
    let stored = memory.get(&empty).copied();
    check_equal("the stored outcome of the empty board", stored, Some(0));
    let stored = memory.get(&board_of("XO.......")).copied();
    check_equal("the stored outcome of XO.......", stored, Some(1));
}

fn test_use_the_memory() {
    // The stored number is wrong on purpose. That shows whether it is used.
    let board = board_of("XX.OO....");
    let result = outcome_with_memory(&board, &mut HashMap::from([(board, -1)]));
    check_equal(
        "the outcome of XX.OO...., with -1 in the memory",
        result,
        -1,
    );
}

fn test_pass_the_memory_on() {
    // Here, the wrong numbers are stored for all boards after the next move.
    let mut memory = HashMap::from([(board_of("XOXXOOOXX"), -1)]);
    let result = outcome_with_memory(&board_of("XOXXOOOX."), &mut memory);
    check_equal("the outcome of XOXXOOOX.", result, -1);
}

fn test_several_boards() {
    let boards = [
        ("XXXOO....", 1),
        ("XX.OO.X..", -1),
        ("XX..O....", 0),
        ("X.X.O.O..", 1),
    ];
    for (board, expected) in boards {
        let result = outcome_with_memory(&board_of(board), &mut HashMap::new());
        check_equal(&format!("the outcome of {board}"), result, expected);
    }
}

fn main() {
    run_tests![
        test_the_empty_board,
        test_use_the_memory,
        test_pass_the_memory_on,
        test_several_boards,
    ];
}
