/// Returns the numbers of the items in the best selection, using the table from best_values.
fn packed_items(items: &[(usize, u32)], mut capacity: usize, table: &[Vec<u32>]) -> Vec<usize> {
    //: begin
    let mut packed = Vec::new();
    for row in (1..=items.len()).rev() {
        if table[row][capacity] != table[row - 1][capacity] {
            packed.push(row - 1);
            capacity -= items[row - 1].0;
        }
    }
    packed.reverse();
    packed
    //: end
}
