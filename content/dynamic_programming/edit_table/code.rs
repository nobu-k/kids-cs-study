/// Returns the distances between the beginnings of `a` (rows) and `b` (columns).
fn edit_table(a: &[char], b: &[char]) -> Vec<Vec<usize>> {
    //: begin
    let mut table = vec![(0..=b.len()).collect::<Vec<usize>>()];
    for i in 1..=a.len() {
        let previous = &table[i - 1];
        let mut row = vec![i];
        for j in 1..=b.len() {
            let (diagonal, above, left) = (previous[j - 1], previous[j], row[j - 1]);
            row.push(fewest_changes(a[i - 1], b[j - 1], diagonal, above, left));
        }
        table.push(row);
    }
    table
    //: end
}
