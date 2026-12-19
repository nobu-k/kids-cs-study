/// Returns the fingerprint of a text and the fingerprint before it.
fn link(before: u64, text: &str) -> u64 {
    fingerprint(&format!("{before} {text}"))
}

/// Returns the position of the first block with a wrong fingerprint, or `None`.
fn first_wrong_block(blocks: &[(&str, u64)]) -> Option<usize> {
    //: begin
    let mut before = 0;
    for (position, &(text, stored)) in blocks.iter().enumerate() {
        if link(before, text) != stored {
            return Some(position);
        }
        before = stored;
    }
    None
    //: end
}
