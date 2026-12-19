/// Returns the first free blocks, or `None` if there are not enough.
fn take_blocks(used: &[bool], count: usize) -> Option<Vec<usize>> {
    //: begin
    let mut free: Vec<usize> = (0..used.len()).filter(|&block| !used[block]).collect();
    if free.len() < count {
        return None;
    }
    free.truncate(count);
    Some(free)
    //: end
}
