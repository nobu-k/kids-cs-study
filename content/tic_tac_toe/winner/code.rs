/// Returns the player who has three in a line, 'X' or 'O', if there is one.
fn winner(board: &Board) -> Option<char> {
    //: begin
    for [a, b, c] in LINES {
        if board[a] != '.' && board[a] == board[b] && board[b] == board[c] {
            return Some(board[a]);
        }
    }
    None
    //: end
}
