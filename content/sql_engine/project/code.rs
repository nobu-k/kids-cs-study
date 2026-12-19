/// Returns a table with these columns only.
fn project(table: &Table, names: &[&str]) -> Table {
    let place = |name: &&str| {
        table
            .columns
            .iter()
            .position(|other| other == name)
            .unwrap()
    };
    //: begin
    let places: Vec<usize> = names.iter().map(place).collect();
    let mut result = table.clone();
    for row in &mut result.rows {
        *row = places.iter().map(|&place| row[place].clone()).collect();
    }
    result.columns = names.iter().map(|name| name.to_string()).collect();
    result
    //: end
}
