/// Returns whether `program` waits for a deadlock.
fn is_stuck(waits_for: &HashMap<usize, usize>, mut program: usize) -> bool {
    //: begin
    let mut visited = HashSet::new();
    while let Some(&next) = waits_for.get(&program) {
        if !visited.insert(program) {
            return true;
        }
        program = next;
    }
    false
    //: end
}
