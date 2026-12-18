/// Returns the boards after each possible move, in the order of the cells.
fn next_boards(board: &Board) -> Vec<Board> {
    //: begin
    let player = next_player(board);
    let mut result = Vec::new();
    for cell in 0..9 {
        if board[cell] == '.' {
            let mut next = *board;
            next[cell] = player;
            result.push(next);
        }
    }
    result
    //: end
}
