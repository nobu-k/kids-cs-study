/// Returns the row of the edit table below `previous`, for one more `letter`.
fn next_row(previous: &[usize], letter: char, word: &[char]) -> Vec<usize> {
    //: begin
    let mut row = vec![previous[0] + 1];
    for j in 1..=word.len() {
        if word[j - 1] == letter {
            row.push(previous[j - 1]);
        } else {
            row.push(1 + previous[j - 1].min(previous[j]).min(row[j - 1]));
        }
    }
    row
    //: end
}
