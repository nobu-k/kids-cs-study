/// Returns the output of commands that are connected with pipes.
fn run_pipeline(line: &str, lines: &[Line]) -> Vec<Line> {
    //: begin
    let mut lines = lines.to_vec();
    for command in line.split('|') {
        let words: Vec<&str> = command.split_whitespace().collect();
        lines = run_command(&words, &lines);
    }
    lines
    //: end
}
