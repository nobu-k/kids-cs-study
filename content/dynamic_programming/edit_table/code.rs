/// Returns the distances between the beginnings of `a` (rows) and `b` (columns).
fn edit_table(a: &[char], b: &[char]) -> Vec<Vec<usize>> {
    //: begin
    let mut table = vec![(0..=b.len()).collect::<Vec<usize>>()];
    for i in 1..=a.len() {
        let above = &table[i - 1];
        let mut row = vec![i];
        for j in 1..=b.len() {
            let left = row[j - 1];
            row.push(fewest_changes(a[i - 1], b[j - 1], above[j - 1], above[j], left));
        }
        table.push(row);
    }
    table
    //: end
}
