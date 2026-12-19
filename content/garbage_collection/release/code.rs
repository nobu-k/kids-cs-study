/// One reference to the object has disappeared.
fn release(memory: &mut Memory, counts: &mut BTreeMap<u32, u32>, number: u32) {
    //: begin
    *counts.get_mut(&number).unwrap() -= 1;
    if counts[&number] == 0 {
        for other in memory.remove(&number).unwrap() {
            release(memory, counts, other);
        }
    }
    //: end
}
