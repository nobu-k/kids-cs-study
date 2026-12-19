/// Returns the lines of the maze in which the given walls are opened.
fn draw_maze(width: usize, height: usize, opened: &[(usize, usize)]) -> Vec<String> {
    //: begin
    let mut rows = vec![vec!['#'; 2 * width + 1]; 2 * height + 1];
    for y in 0..height {
        for x in 0..width {
            rows[2 * y + 1][2 * x + 1] = ' ';
        }
    }
    for &(a, b) in opened {
        rows[a / width + b / width + 1][a % width + b % width + 1] = ' ';
    }
    rows[1][1] = 'S';
    rows[2 * height - 1][2 * width - 1] = 'G';
    rows.iter().map(|row| row.iter().collect()).collect()
    //: end
}
