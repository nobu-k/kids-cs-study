/// Searches the shortest way from `start` to GOAL. Returns a map with the previous
/// board for each board that was found. For `start`, it is `None`.
fn explore(start: &Board) -> HashMap<Board, Option<Board>> {
    //: begin
    let mut previous = HashMap::from([(*start, None)]);
    let mut moves = HashMap::from([(*start, 0)]);
    let mut heap = MinHeap::new();
    heap.push((estimate(start), *start));
    while let Some((_, board)) = heap.pop() {
        if board == GOAL {
            break;
        }
        for neighbor in next_boards(&board) {
            let count = moves[&board] + 1;
            if moves.get(&neighbor).is_none_or(|&known| count < known) {
                moves.insert(neighbor, count);
                previous.insert(neighbor, Some(board));
                heap.push((count + estimate(&neighbor), neighbor));
            }
        }
    }
    previous
    //: end
}
