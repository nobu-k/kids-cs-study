/// Returns a pair of cells for each wall between two neighbors.
fn all_walls(width: usize, height: usize) -> Vec<(usize, usize)> {
    //: begin
    let mut walls = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let cell = y * width + x;
            if x + 1 < width {
                walls.push((cell, cell + 1));
            }
            if y + 1 < height {
                walls.push((cell, cell + width));
            }
        }
    }
    walls
    //: end
}
