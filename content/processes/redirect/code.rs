/// Returns the command, the input file and the output file.
fn redirect<'a>(words: &[&'a str]) -> (Vec<&'a str>, Option<&'a str>, Option<&'a str>) {
    let mut command = Vec::new();
    let (mut input, mut output) = (None, None);
    //: bug
    // TODO: go through the words
    command.push("");
    (input, output) = (Some(""), Some(""));
    //: begin
    let mut words = words.iter().copied();
    while let Some(word) = words.next() {
        match word {
            "<" => input = words.next(),
            ">" => output = words.next(),
            _ => command.push(word),
        }
    }
    //: end
    (command, input, output)
}
