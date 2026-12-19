/// Returns the value that more than half of all computers have voted for.
fn majority<'a>(votes: &[&'a str], computers: usize) -> Option<&'a str> {
    //: begin
    let count = |value: &str| votes.iter().filter(|&&vote| vote == value).count();
    votes
        .iter()
        .copied()
        .find(|value| 2 * count(value) > computers)
    //: end
}
