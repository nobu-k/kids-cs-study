/// Unites the groups of `a` and `b`. Returns false if they are the same group.
fn union(parents: &mut [usize], a: usize, b: usize) -> bool {
    //: begin
    let root_a = find(parents, a);
    let root_b = find(parents, b);
    if root_a == root_b {
        return false;
    }
    parents[root_b] = root_a;
    true
    //: end
}
