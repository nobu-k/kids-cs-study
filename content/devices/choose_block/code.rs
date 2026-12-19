/// Returns the free block that has been erased least often.
fn choose_block(erased: &[u32], used: &[bool]) -> Option<usize> {
    //: begin
    let free = (0..erased.len()).filter(|&block| !used[block]);
    free.min_by_key(|&block| erased[block])
    //: end
}
