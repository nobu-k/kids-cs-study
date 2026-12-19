/// Returns the changes that turn `a` into `b`, using the table from edit_table.
fn edit_steps(a: &[char], b: &[char], table: &[Vec<usize>]) -> Vec<String> {
    //: begin
    let mut steps = Vec::new();
    let (mut i, mut j) = (a.len(), b.len());
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
            steps.push(format!("keep {}", a[i - 1]));
            (i, j) = (i - 1, j - 1);
        } else if i > 0 && j > 0 && table[i - 1][j - 1] + 1 == table[i][j] {
            steps.push(format!("replace {} by {}", a[i - 1], b[j - 1]));
            (i, j) = (i - 1, j - 1);
        } else if i > 0 && table[i - 1][j] + 1 == table[i][j] {
            steps.push(format!("delete {}", a[i - 1]));
            i -= 1;
        } else {
            steps.push(format!("insert {}", b[j - 1]));
            j -= 1;
        }
    }
    steps.reverse();
    steps
    //: end
}
