/// Returns 1 if X wins, -1 if O wins, and 0 for a draw, if nobody makes mistakes.
/// `memory` has the outcomes that are known already.
fn outcome_with_memory(board: &Board, memory: &mut HashMap<Board, i32>) -> i32 {
    //: bug
    // TODO: use the memory. Everything else is right already.
    let result = match winner(board) {
        Some('X') => 1,
        Some(_) => -1,
        None => {
            let boards = next_boards(board);
            let outcomes = boards.iter().map(|next| outcome_with_memory(next, memory));
            let best = if next_player(board) == 'X' {
                outcomes.max()
            } else {
                outcomes.min()
            };
            // Without an empty cell, there are no next boards.
            best.unwrap_or(0)
        }
    };
    result
    //: begin
    if let Some(&known) = memory.get(board) {
        return known;
    }
    let result = match winner(board) {
        Some('X') => 1,
        Some(_) => -1,
        None => {
            let boards = next_boards(board);
            let outcomes = boards.iter().map(|next| outcome_with_memory(next, memory));
            let best = if next_player(board) == 'X' {
                outcomes.max()
            } else {
                outcomes.min()
            };
            // Without an empty cell, there are no next boards.
            best.unwrap_or(0)
        }
    };
    memory.insert(*board, result);
    result
    //: end
}
