/// Returns a map that has each cell that can be reached from `start` as a key. The
/// value is the cell before it on a shortest way from `start`. For `start` itself,
/// it is `None`.
fn explore(maze: &Maze, start: Position) -> HashMap<Position, Option<Position>> {
    //: begin
    let mut previous = HashMap::from([(start, None)]);
    let mut queue = VecDeque::from([start]);
    while let Some(cell) = queue.pop_front() {
        for neighbor in open_neighbors(maze, cell) {
            if previous.contains_key(&neighbor) {
                continue;
            }
            previous.insert(neighbor, Some(cell));
            queue.push_back(neighbor);
        }
    }
    previous
    //: end
}
