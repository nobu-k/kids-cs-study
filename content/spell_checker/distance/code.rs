/// Returns the smallest number of changes that turn `a` into `b`.
fn distance(a: &str, b: &str) -> usize {
    //: begin
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for letter in a.chars() {
        row = next_row(&row, letter, &b);
    }
    row[b.len()]
    //: end
}
