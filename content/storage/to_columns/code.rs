/// Returns the columns of a table.
fn to_columns(rows: &[Vec<i64>]) -> Vec<Vec<i64>> {
    if rows.is_empty() {
        return Vec::new();
    }
    let mut columns = vec![Vec::new(); rows[0].len()];
    //: bug
    // TODO: put each value into its column
    columns[0].push(0);
    //: begin
    for row in rows {
        for (column, value) in columns.iter_mut().zip(row) {
            column.push(*value);
        }
    }
    //: end
    columns
}
