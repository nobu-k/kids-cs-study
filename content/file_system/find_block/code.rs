/// Returns where the block with this index of a file is stored.
fn find_block(direct: &[u32], indirect: &[u32], index: usize) -> Option<u32> {
    //: begin
    if index < direct.len() {
        return Some(direct[index]);
    }
    indirect.get(index - direct.len()).copied()
    //: end
}
