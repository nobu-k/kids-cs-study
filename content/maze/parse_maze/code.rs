/// Returns the rows of the map, each of them as a list of characters.
fn parse_maze(text: &str) -> Maze {
    //: begin
    text.lines().map(|line| line.chars().collect()).collect()
    //: end
}
