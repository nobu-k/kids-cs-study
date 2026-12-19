/// Returns the table sorted by a column.
fn sort_rows(table: &Table, name: &str, descending: bool) -> Table {
    //: begin
    let place = table
        .columns
        .iter()
        .position(|other| other == name)
        .unwrap();
    let mut result = table.clone();
    result.rows.sort_by(|a, b| {
        let order = a[place].cmp(&b[place]);
        if descending { order.reverse() } else { order }
    });
    result
    //: end
}
