/// Returns the pairs of rows with equal values in these columns.
fn join(left: &Table, right: &Table, left_name: &str, right_name: &str) -> Table {
    let i = left
        .columns
        .iter()
        .position(|other| other == left_name)
        .unwrap();
    let j = right
        .columns
        .iter()
        .position(|other| other == right_name)
        .unwrap();
    let mut rows = Vec::new();
    //: bug
    // TODO: compare each row of `left` with each row of `right`
    //: begin
    for first in &left.rows {
        for second in &right.rows {
            if first[i] == second[j] {
                rows.push([&first[..], &second[..]].concat());
            }
        }
    }
    //: end
    Table {
        columns: [&left.columns[..], &right.columns[..]].concat(),
        rows,
    }
}
