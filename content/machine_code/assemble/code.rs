/// Returns the program for the lines, as a list of pairs.
fn assemble<'a>(lines: &[&'a str]) -> Vec<Instruction<'a>> {
    let labels = find_labels(lines);
    //: begin
    let mut program = Vec::new();
    for &line in lines {
        if !line.ends_with(':') {
            let (name, word) = line.split_once(' ').unwrap_or((line, "0"));
            let number = match labels.get(word) {
                Some(&position) => position,
                None => word.parse().unwrap(),
            };
            program.push((name, number));
        }
    }
    program
    //: end
}
