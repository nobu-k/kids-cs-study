/// Returns the walls to open so that there is exactly one way between any two cells.
fn open_walls(cell_count: usize, walls: &[(usize, usize)]) -> Vec<(usize, usize)> {
    //: begin
    let mut parents: Vec<usize> = (0..cell_count).collect();
    let mut opened = Vec::new();
    for &(a, b) in walls {
        if union(&mut parents, a, b) {
            opened.push((a, b));
        }
    }
    opened
    //: end
}
