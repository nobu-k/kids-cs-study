/// Returns the rows for which the condition holds, as a table.
fn choose_rows(table: &Table, name: &str, operator: &str, value: &Value) -> Table {
    //: begin
    let place = table
        .columns
        .iter()
        .position(|other| other == name)
        .unwrap();
    let mut result = table.clone();
    result.rows.retain(|row| match operator {
        "=" => row[place] == *value,
        "<" => row[place] < *value,
        _ => row[place] > *value,
    });
    result
    //: end
}
