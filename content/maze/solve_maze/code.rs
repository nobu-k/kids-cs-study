/// Returns the map with a shortest way from S to G drawn into it, or `None` if
/// there is no way.
fn solve_maze(text: &str) -> Option<String> {
    //: begin
    let maze = parse_maze(text);
    let start = find_cell(&maze, 'S')?;
    let goal = find_cell(&maze, 'G')?;
    let path = walk_back(&explore(&maze, start), goal)?;
    Some(draw_path(&maze, &path))
    //: end
}
