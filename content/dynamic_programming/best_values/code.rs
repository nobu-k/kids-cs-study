/// Returns the table of the best values: a row for each number of items, a column for each capacity.
fn best_values(items: &[(usize, u32)], capacity: usize) -> Vec<Vec<u32>> {
    //: begin
    let mut table = vec![vec![0; capacity + 1]];
    for &(weight, value) in items {
        let previous = &table[table.len() - 1];
        let mut row = Vec::new();
        for c in 0..=capacity {
            row.push(best_with_item(previous, c, weight, value));
        }
        table.push(row);
    }
    table
    //: end
}
