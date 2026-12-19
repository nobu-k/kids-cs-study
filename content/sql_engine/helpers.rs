/// Shows a table on the page.
fn show_table(caption: &str, table: &Table) {
    let cell = |value: &Value| match value {
        Number(number) => format!("\"{number}\""),
        Text(text) => format!("{text:?}"),
    };
    let row = |row: &Vec<Value>| format!("[{}]", row.iter().map(cell).collect::<Vec<_>>().join(","));
    let rows: Vec<String> = table.rows.iter().map(row).collect();
    let (columns, rows) = (&table.columns, rows.join(","));
    println!("@table\t{caption}\t{{\"columns\":{columns:?},\"rows\":[{rows}]}}");
}
