/// Returns the root of the group to which `element` belongs.
fn find(parents: &[usize], mut element: usize) -> usize {
    //: begin
    while parents[element] != element {
        element = parents[element];
    }
    element
    //: end
}
