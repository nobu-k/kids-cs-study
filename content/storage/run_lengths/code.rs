/// Returns pairs of a value and how many times it stands there in a row.
fn run_lengths<'a>(column: &[&'a str]) -> Vec<(&'a str, usize)> {
    let mut runs: Vec<(&str, usize)> = Vec::new();
    //: bug
    // TODO: go through the column
    //: begin
    for &value in column {
        match runs.last_mut() {
            Some((last, count)) if *last == value => *count += 1,
            _ => runs.push((value, 1)),
        }
    }
    //: end
    runs
}
