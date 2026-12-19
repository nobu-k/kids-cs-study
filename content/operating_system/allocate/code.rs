/// Takes `size` addresses from the first hole that is large enough. Returns the first one.
fn allocate(holes: &mut Vec<Hole>, size: usize) -> Option<usize> {
    //: begin
    for i in 0..holes.len() {
        let (start, length) = holes[i];
        if length >= size {
            holes[i] = (start + size, length - size);
            if length == size {
                holes.remove(i);
            }
            return Some(start);
        }
    }
    None
    //: end
}
