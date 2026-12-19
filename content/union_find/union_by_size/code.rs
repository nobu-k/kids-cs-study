/// Unites the groups of `a` and `b`, and attaches the smaller tree to the larger one.
fn union_by_size(parents: &mut [usize], sizes: &mut [usize], a: usize, b: usize) -> bool {
    //: begin
    let mut root_a = find(parents, a);
    let mut root_b = find(parents, b);
    if root_a == root_b {
        return false;
    }
    if sizes[root_a] < sizes[root_b] {
        std::mem::swap(&mut root_a, &mut root_b);
    }
    parents[root_b] = root_a;
    sizes[root_a] += sizes[root_b];
    true
    //: end
}
