/// Returns the root, and lets all elements on the way there point to it.
fn find_and_shorten(parents: &mut [usize], mut element: usize) -> usize {
    //: begin
    let root = find(parents, element);
    while parents[element] != root {
        let parent = parents[element];
        parents[element] = root;
        element = parent;
    }
    root
    //: end
}
