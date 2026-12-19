/// Returns the value of a key, reading only one block of the table.
fn find_in_table<'a>(
    table: &[(&str, &'a str)],
    index: &[(&str, usize)],
    step: usize,
    key: &str,
) -> Option<&'a str> {
    //: begin
    let start = index.iter().rev().find(|(first, _)| *first <= key)?.1;
    let block = table.iter().skip(start).take(step);
    block
        .filter(|(other, _)| *other == key)
        .map(|(_, value)| *value)
        .next()
    //: end
}
