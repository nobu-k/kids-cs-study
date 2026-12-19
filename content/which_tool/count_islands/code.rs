/// Returns the number of islands on the map. `#` is land, `.` is water.
fn count_islands(rows: &[&str]) -> usize {
    // The column and the row of each cell with land.
    let mut land: HashSet<(i32, i32)> = HashSet::new();
    for (y, row) in (0..).zip(rows) {
        let cells = (0..).zip(row.chars());
        land.extend(cells.filter(|cell| cell.1 == '#').map(|(x, _)| (x, y)));
    }
    //: begin
    let mut islands = 0;
    for start in land.clone() {
        if !land.remove(&start) {
            continue;
        }
        islands += 1;
        let mut waiting = vec![start];
        while let Some((x, y)) = waiting.pop() {
            for neighbor in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if land.remove(&neighbor) {
                    waiting.push(neighbor);
                }
            }
        }
    }
    islands
    //: end
}
