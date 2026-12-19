/// Returns a table with each value of a column, and how many rows have it.
fn count_groups(table: &Table, name: &str) -> Table {
    let place = table
        .columns
        .iter()
        .position(|other| other == name)
        .unwrap();
    let mut counts: BTreeMap<Value, i64> = BTreeMap::new();
    //: bug
    // TODO: count the values at `place`
    //: begin
    for row in &table.rows {
        *counts.entry(row[place].clone()).or_default() += 1;
    }
    //: end
    let columns = vec![name.to_string(), "count".to_string()];
    let rows = counts
        .into_iter()
        .map(|(value, count)| vec![value, Number(count)]);
    Table {
        columns,
        rows: rows.collect(),
    }
}
