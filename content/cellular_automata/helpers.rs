/// The living cells of a grid in color.
fn picture_of(grid: &[Vec<u8>]) -> Vec<String> {
    let cell = |&cell: &u8| if cell == 1 { 'g' } else { '.' };
    grid.iter()
        .map(|row| row.iter().map(cell).collect())
        .collect()
}

/// Creates a grid from texts. A # is a living cell.
fn grid_of(rows: &[&str]) -> Vec<Vec<u8>> {
    let row = |row: &&str| row.chars().map(|cell| (cell == '#') as u8).collect();
    rows.iter().map(row).collect()
}
