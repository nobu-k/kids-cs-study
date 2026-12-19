/// Returns a step as a text, e.g. "keep l" or "replace h by m".
fn describe(step: &str, a: &[char], b: &[char], i: usize, j: usize) -> String {
    match step {
        "replace" => format!("replace {} by {}", a[i - 1], b[j - 1]),
        "insert" => format!("insert {}", b[j - 1]),
        _ => format!("{step} {}", a[i - 1]),
    }
}

/// Returns the changes that turn `a` into `b`, using the table from edit_table.
fn edit_steps(a: &[char], b: &[char], table: &[Vec<usize>]) -> Vec<String> {
    //: begin
    let mut steps = Vec::new();
    let (mut i, mut j) = (a.len(), b.len());
    while i > 0 || j > 0 {
        let step = last_step(a, b, table, i, j);
        steps.push(describe(step, a, b, i, j));
        if step != "insert" {
            i -= 1;
        }
        if step != "delete" {
            j -= 1;
        }
    }
    steps.reverse();
    steps
    //: end
}
