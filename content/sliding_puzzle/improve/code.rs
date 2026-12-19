/// Stores the way to `neighbor` over `board` if it is the first or a shorter one.
/// Returns whether it was stored.
fn improve(
    neighbor: Board,
    board: Board,
    moves: &mut HashMap<Board, usize>,
    previous: &mut HashMap<Board, Option<Board>>,
) -> bool {
    //: begin
    let count = moves[&board] + 1;
    if moves.get(&neighbor).is_some_and(|&known| known <= count) {
        return false;
    }
    moves.insert(neighbor, count);
    previous.insert(neighbor, Some(board));
    true
    //: end
}
