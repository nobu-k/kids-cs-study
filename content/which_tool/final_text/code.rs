/// Returns the words in the text after all commands.
///
/// A command is "undo", "redo", or a word to write at the end of the text.
fn final_text<'a>(commands: &[&'a str]) -> Vec<&'a str> {
    //: begin
    let mut words = Vec::new();
    let mut undone = Vec::new();
    for &command in commands {
        match command {
            "undo" => undone.extend(words.pop()),
            "redo" => words.extend(undone.pop()),
            word => {
                words.push(word);
                undone.clear();
            }
        }
    }
    words
    //: end
}
