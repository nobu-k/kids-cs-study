/// Searches the shortest way from `start` to GOAL. Returns a map with the previous
/// board for each board that was found. For `start`, it is `None`.
fn explore(start: &Board) -> HashMap<Board, Option<Board>> {
    let mut previous: HashMap<Board, Option<Board>> = HashMap::from([(*start, None)]);
    let mut moves = HashMap::from([(*start, 0)]);
    let mut heap = MinHeap::new();
    heap.push((estimate(start), *start));
    //: begin
    while let Some((_, board)) = heap.pop() {
        if board == GOAL {
            break;
        }
        for neighbor in next_boards(&board) {
            if improve(neighbor, board, &mut moves, &mut previous) {
                heap.push((moves[&neighbor] + estimate(&neighbor), neighbor));
            }
        }
    }
    previous
    //: end
}
