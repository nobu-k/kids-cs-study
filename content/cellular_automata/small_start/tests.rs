fn test_play_it() {
    let pattern = grid_of(&small_start());
    let size = 44;
    let mut grid = vec![vec![0; size]; size];
    for (i, row) in pattern.iter().enumerate() {
        let left = (size - row.len()) / 2;
        grid[(size - pattern.len()) / 2 + i][left..left + row.len()].copy_from_slice(row);
    }
    let count = |grid: &Vec<Vec<u8>>| grid.iter().flatten().map(|&cell| cell as usize).sum();
    let cells: usize = count(&grid);
    for generation in 0..=100 {
        if generation % 2 == 0 {
            show_picture(&format!("Generation {generation}"), &picture_of(&grid));
        }
        if generation < 100 {
            grid = next_generation(&grid);
        }
    }
    check_equal("at most five cells", cells <= 5, true);
    let alive: usize = count(&grid);
    let what = format!("{alive} cells are alive after 100 generations. Is that at least 50?");
    check_equal(&what, alive >= 50, true);
}

fn main() {
    run_tests![test_play_it];
}
