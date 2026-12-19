/// Returns how the entry in row `i` and column `j` of the table from edit_table came
/// about: "keep", "replace", "delete" or "insert".
fn last_step(a: &[char], b: &[char], table: &[Vec<usize>], i: usize, j: usize) -> &'static str {
    //: begin
    if i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            return "keep";
        }
        if table[i - 1][j - 1] + 1 == table[i][j] {
            return "replace";
        }
    }
    if i > 0 && table[i - 1][j] + 1 == table[i][j] {
        return "delete";
    }
    "insert"
    //: end
}
