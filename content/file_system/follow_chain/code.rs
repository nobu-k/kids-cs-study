/// Returns the blocks of a file. `following` has the next block of each block.
fn follow_chain(following: &[Option<usize>], first: usize) -> Vec<usize> {
    //: begin
    let mut blocks = vec![first];
    let mut block = first;
    while let Some(next) = following[block] {
        blocks.push(next);
        block = next;
    }
    blocks
    //: end
}
