/// Returns the number of islands on the map. `#` is land, `.` is water.
fn count_islands(rows: &[&str]) -> usize {
    //: begin
    let mut cells: Vec<Vec<char>> = rows.iter().map(|row| row.chars().collect()).collect();
    let mut islands = 0;
    for y in 0..cells.len() {
        for x in 0..cells[y].len() {
            if cells[y][x] != '#' {
                continue;
            }
            // Turn the whole island into water.
            islands += 1;
            let mut waiting = vec![(x, y)];
            while let Some((x, y)) = waiting.pop() {
                cells[y][x] = '.';
                let left_and_up = [(x.wrapping_sub(1), y), (x, y.wrapping_sub(1))];
                let right_and_down = [(x + 1, y), (x, y + 1)];
                for (x, y) in left_and_up.into_iter().chain(right_and_down) {
                    if cells.get(y).and_then(|row| row.get(x)) == Some(&'#') {
                        waiting.push((x, y));
                    }
                }
            }
        }
    }
    islands
    //: end
}
