/// Returns the youngest transaction in a circle of waiting ones.
fn find_victim(waits: &BTreeMap<u32, u32>) -> Option<u32> {
    //: begin
    let is_in_circle = |start: &u32| {
        let mut current = waits[start];
        for _ in waits {
            if current != *start {
                current = *waits.get(&current).unwrap_or(&current);
            }
        }
        current == *start
    };
    waits.keys().copied().filter(is_in_circle).max()
    //: end
}
