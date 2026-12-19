/// Returns the words of a shortest ladder from `start` to `goal`, or `None` if there
/// is none.
fn find_ladder(words: &[&str], start: &str, goal: &str) -> Option<Vec<String>> {
    //: begin
    let index = build_index(words);
    let steps = steps_to(&index, goal);
    if !steps.contains_key(start) {
        return None;
    }
    let mut ladder = vec![start.to_string()];
    while let Some(word) = next_word(&index, &steps, &ladder[ladder.len() - 1]) {
        ladder.push(word);
    }
    Some(ladder)
    //: end
}
