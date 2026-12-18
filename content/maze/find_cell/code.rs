/// Returns the position (row, column) of the character `wanted`, if there is one.
fn find_cell(maze: &Maze, wanted: char) -> Option<Position> {
    //: begin
    for (row, cells) in maze.iter().enumerate() {
        for (column, &cell) in cells.iter().enumerate() {
            if cell == wanted {
                return Some((row, column));
            }
        }
    }
    None
    //: end
}
