/// Returns the sorted holes, with neighbors merged into one.
fn merge_holes(holes: &[Hole]) -> Vec<Hole> {
    //: begin
    let mut result: Vec<Hole> = Vec::new();
    for &(start, length) in holes {
        match result.last_mut() {
            Some(last) if last.0 + last.1 == start => last.1 += length,
            _ => result.push((start, length)),
        }
    }
    result
    //: end
}
