/// Returns a neighbor of `word` that is one step closer to the goal. `steps` has the
/// number of steps to the goal for each word. Returns `None` if `word` is the goal.
fn next_word(index: &Index, steps: &HashMap<String, usize>, word: &str) -> Option<String> {
    //: begin
    for neighbor in neighbors(index, word) {
        if steps[&neighbor] < steps[word] {
            return Some(neighbor);
        }
    }
    None
    //: end
}
