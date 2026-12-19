/// Removes all objects that cannot be reached. Returns their number.
fn sweep(memory: &mut Memory, roots: &[u32]) -> usize {
    //: begin
    let marked = mark(memory, roots);
    let before = memory.len();
    memory.retain(|number, _| marked.contains(number));
    before - memory.len()
    //: end
}
