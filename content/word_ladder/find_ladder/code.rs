/// Returns the words of a shortest ladder from `start` to `goal`, or `None` if there
/// is none.
fn find_ladder(words: &[&str], start: &str, goal: &str) -> Option<Vec<String>> {
    //: begin
    let index = build_index(words);
    let steps = steps_to(&index, goal);
    let mut count = *steps.get(start)?;
    let mut word = start.to_string();
    let mut ladder = vec![word.clone()];
    while count > 0 {
        count -= 1;
        let mut candidates = neighbors(&index, &word).into_iter();
        word = candidates.find(|neighbor| steps[neighbor] == count)?;
        ladder.push(word.clone());
    }
    Some(ladder)
    //: end
}
