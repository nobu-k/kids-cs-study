/// Calculates the value of `line`. If it begins with "name =", stores the value.
fn run_line(line: &str, variables: &mut HashMap<String, f64>) -> Result<f64, String> {
    //: begin
    let mut words = split_words(line);
    let mut name = None;
    if words.get(1).is_some_and(|word| word == "=") {
        name = words.pop_front();
        words.pop_front();
    }
    let expression = parse_sum(&mut words)?;
    if let Some(word) = words.front() {
        return Err(format!("{word} is not expected here"));
    }
    let value = evaluate(&expression, variables)?;
    if let Some(name) = name {
        variables.insert(name, value);
    }
    Ok(value)
    //: end
}
