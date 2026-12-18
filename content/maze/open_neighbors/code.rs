/// Returns the positions next to `position` that are on the map and not a wall.
fn open_neighbors(maze: &Maze, position: Position) -> Vec<Position> {
    //: begin
    let (row, column) = position;
    let mut candidates = vec![(row + 1, column), (row, column + 1)];
    if row > 0 {
        candidates.push((row - 1, column));
    }
    if column > 0 {
        candidates.push((row, column - 1));
    }
    candidates.retain(|&(r, c)| r < maze.len() && c < maze[r].len() && maze[r][c] != '#');
    candidates
    //: end
}
