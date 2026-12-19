/// Returns the lines that a command prints when it reads these lines.
fn run_command(words: &[&str], lines: &[Line]) -> Vec<Line> {
    let mut lines = lines.to_vec();
    match words {
        ["grep", text] => lines.retain(|line| line.contains(text)),
        //: bug
        // TODO: add the cases for sort, head and uniq
        //: begin
        ["sort"] => lines.sort(),
        ["head", count] => lines.truncate(count.parse().unwrap()),
        ["uniq"] => lines.dedup(),
        //: end
        _ => {}
    }
    lines
}
