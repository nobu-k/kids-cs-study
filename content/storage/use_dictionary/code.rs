/// Returns the different values, and the index of each value of the column.
fn use_dictionary<'a>(column: &[&'a str]) -> (Vec<&'a str>, Vec<usize>) {
    let mut words = Vec::new();
    let mut codes = Vec::new();
    //: bug
    // TODO: go through the column
    words.push("");
    codes.push(0);
    //: begin
    for &value in column {
        let found = words.iter().position(|&word| word == value);
        codes.push(found.unwrap_or(words.len()));
        if found.is_none() {
            words.push(value);
        }
    }
    //: end
    (words, codes)
}
