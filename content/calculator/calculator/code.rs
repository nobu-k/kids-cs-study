/// Runs all lines, and returns the result of each line as a text.
fn run_program(lines: &[&str]) -> Vec<String> {
    let mut variables: HashMap<String, f64> = HashMap::new();
    let mut results: Vec<String> = Vec::new();
    //: bug
    todo!("write your code here");
    //: begin
    for line in lines {
        match run_line(line, &mut variables) {
            Ok(value) => results.push(value.to_string()),
            Err(message) => results.push(format!("mistake: {message}")),
        }
    }
    //: end
    results
}
