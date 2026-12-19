/// Returns the set of all objects that can be reached from the roots.
fn mark(memory: &Memory, roots: &[u32]) -> BTreeSet<u32> {
    //: begin
    let mut marked = BTreeSet::new();
    let mut stack = roots.to_vec();
    while let Some(number) = stack.pop() {
        if marked.insert(number) {
            stack.extend(&memory[&number]);
        }
    }
    marked
    //: end
}
