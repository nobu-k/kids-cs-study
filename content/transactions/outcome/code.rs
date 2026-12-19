/// Returns "commit" if everybody has agreed, and "abort" otherwise.
fn outcome(answers: &[Option<&str>]) -> &'static str {
    //: begin
    if answers.iter().all(|answer| *answer == Some("yes")) {
        "commit"
    } else {
        "abort"
    }
    //: end
}
