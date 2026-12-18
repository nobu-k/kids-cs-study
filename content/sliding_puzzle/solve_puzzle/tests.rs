/// Prints the boards next to each other, eight in a line.
fn show(boards: &[Board]) {
    for line in boards.chunks(8) {
        for row in 0..3 {
            let rows = line.iter().map(|board| {
                let cells = &board[3 * row..3 * row + 3];
                format!("{} {} {}", cells[0], cells[1], cells[2]).replace('0', " ")
            });
            println!("{}", rows.collect::<Vec<String>>().join("    "));
        }
        println!();
    }
}

#[track_caller]
fn check(board: Board, moves: usize) -> Vec<Board> {
    let Some(solution) = solve_puzzle(&board) else {
        panic!("solve_puzzle(&{board:?}) has not found the solution");
    };
    let ends = (solution[0], solution[solution.len() - 1]);
    check_equal("the first and the last board", ends, (board, GOAL));
    for pair in solution.windows(2) {
        if !next_boards(&pair[0]).contains(&pair[1]) {
            panic!("there is no move from {:?} to {:?}", pair[0], pair[1]);
        }
    }
    let what = format!("the number of moves from {board:?}");
    check_equal(&what, solution.len() - 1, moves);
    solution
}

fn test_it_is_solved_already() {
    check_equal("solve_puzzle(&GOAL)", solve_puzzle(&GOAL), Some(vec![GOAL]));
}

fn test_one_move() {
    check([1, 2, 3, 4, 5, 6, 7, 0, 8], 1);
}

fn test_the_board_from_the_beginning() {
    show(&check([8, 1, 3, 4, 0, 2, 7, 6, 5], 14));
}

fn test_one_of_the_hardest_boards() {
    check([8, 6, 7, 2, 5, 4, 3, 0, 1], 31);
}

fn test_there_is_no_solution() {
    let board = [1, 2, 3, 4, 5, 6, 8, 7, 0];
    check_equal("the solution", solve_puzzle(&board), None);
}

fn main() {
    run_tests![
        test_it_is_solved_already,
        test_one_move,
        test_the_board_from_the_beginning,
        test_one_of_the_hardest_boards,
        test_there_is_no_solution,
    ];
}
