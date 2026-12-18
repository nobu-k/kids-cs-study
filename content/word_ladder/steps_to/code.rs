/// Returns a map with the number of steps from each word to `goal`. Words from
/// which the goal cannot be reached are missing.
fn steps_to(index: &Index, goal: &str) -> HashMap<String, usize> {
    //: begin
    let mut steps = HashMap::from([(goal.to_string(), 0)]);
    let mut queue = VecDeque::from([goal.to_string()]);
    while let Some(word) = queue.pop_front() {
        let count = steps[&word] + 1;
        for neighbor in neighbors(index, &word) {
            if steps.contains_key(&neighbor) {
                continue;
            }
            steps.insert(neighbor.clone(), count);
            queue.push_back(neighbor);
        }
    }
    steps
    //: end
}
