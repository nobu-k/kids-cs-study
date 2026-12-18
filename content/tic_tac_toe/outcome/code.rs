/// Returns 1 if X wins, -1 if O wins, and 0 for a draw, if nobody makes mistakes.
fn outcome(board: &Board) -> i32 {
    //: begin
    match winner(board) {
        Some('X') => return 1,
        Some(_) => return -1,
        None => {}
    }
    let boards = next_boards(board);
    let outcomes = boards.iter().map(outcome);
    let best = if next_player(board) == 'X' {
        outcomes.max()
    } else {
        outcomes.min()
    };
    // Without an empty cell, there are no next boards.
    best.unwrap_or(0)
    //: end
}
