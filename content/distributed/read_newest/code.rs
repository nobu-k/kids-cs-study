/// Returns the newest value, or `None` if the answers may all be old.
fn read_newest<'a>(
    answers: &[(u32, &'a str)],
    written: usize,
    computers: usize,
) -> Option<&'a str> {
    //: begin
    if written + answers.len() <= computers {
        return None;
    }
    answers.iter().max().map(|(_, value)| *value)
    //: end
}
