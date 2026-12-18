/// Returns a number that is not greater than the number of moves to GOAL. It is the
/// sum of the distances of the tiles from their places.
fn estimate(board: &Board) -> usize {
    //: begin
    let mut total = 0;
    for (position, &tile) in board.iter().enumerate() {
        if tile != 0 {
            let goal = tile as usize - 1;
            total += (position / 3).abs_diff(goal / 3) + (position % 3).abs_diff(goal % 3);
        }
    }
    total
    //: end
}
