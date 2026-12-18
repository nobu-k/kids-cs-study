/// Returns whether there are moves that lead from `board` to GOAL.
fn can_be_solved(board: &Board) -> bool {
    //: begin
    let mut inversions = 0;
    for i in 0..9 {
        for j in 0..i {
            if board[i] != 0 && board[j] > board[i] {
                inversions += 1;
            }
        }
    }
    inversions % 2 == 0
    //: end
}
