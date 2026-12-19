/// Returns a board with the given number of empty cells, on which nobody has won yet.
fn board_with(empty: usize) -> [char; 9] {
    let mut board = ['.'; 9];
    for (number, cell) in [0, 1, 2, 4, 3, 5, 7, 6, 8]
        .into_iter()
        .take(9 - empty)
        .enumerate()
    {
        board[cell] = if number % 2 == 0 { 'X' } else { 'O' };
    }
    board
}

fn with_memory(empty: usize) -> std::time::Duration {
    let board = board_with(empty);
    time_of(|| outcome_with_memory(&board, &mut HashMap::new()))
}

fn without_memory(empty: usize) -> std::time::Duration {
    let board = board_with(empty);
    time_of(|| outcome(&board))
}

fn measure_all() {
    println!("@bounded");
    measure(
        "The outcome of a board with n empty cells",
        "n",
        &[3, 4, 5, 6, 7, 8],
        &[
            ("with memory", with_memory),
            ("without memory", without_memory),
        ],
    );
}
