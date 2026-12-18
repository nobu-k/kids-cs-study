/// Returns a board like `board`, but with the positions `a` and `b` exchanged.
fn swapped(board: &Board, a: usize, b: usize) -> Board {
    //: begin
    let mut result = *board;
    result.swap(a, b);
    result
    //: end
}
