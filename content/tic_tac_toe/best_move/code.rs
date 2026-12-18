/// Returns the board after the best move of the player whose turn it is.
fn best_move(board: &Board) -> Board {
    //: begin
    let mut memory = HashMap::new();
    let sign = if next_player(board) == 'X' { 1 } else { -1 };
    let boards = next_boards(board).into_iter();
    let best = boards.max_by_key(|next| sign * outcome_with_memory(next, &mut memory));
    best.expect("the game is over")
    //: end
}
