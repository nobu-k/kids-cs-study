/// Returns the player whose turn it is, 'X' or 'O'.
fn next_player(board: &Board) -> char {
    //: begin
    let count = |player| board.iter().filter(|&&cell| cell == player).count();
    if count('X') == count('O') { 'X' } else { 'O' }
    //: end
}
