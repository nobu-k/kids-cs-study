/// Returns whether the top disk of `source` may be put on `target`.
fn can_move(towers: &[Vec<u32>], source: usize, target: usize) -> bool {
    //: begin
    match (towers[source].last(), towers[target].last()) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(moved), Some(top)) => moved < top,
    }
    //: end
}
