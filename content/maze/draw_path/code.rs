/// Returns the map as text, with a dot for each cell between the ends of `path`.
fn draw_path(maze: &Maze, path: &[Position]) -> String {
    //: begin
    let mut rows = maze.clone();
    for &(row, column) in path {
        if rows[row][column] == ' ' {
            rows[row][column] = '.';
        }
    }
    let lines: Vec<String> = rows.iter().map(|row| row.iter().collect()).collect();
    lines.join("\n")
    //: end
}
