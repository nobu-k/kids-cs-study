/// Creates a board for the tests.
fn board_of(text: &str) -> Board {
    let cells: Vec<char> = text.chars().collect();
    cells.try_into().expect("a board has nine cells")
}

/// Returns the board as text, which is easier to read.
fn text_of(board: &Board) -> String {
    board.iter().collect()
}
