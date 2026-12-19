/// Returns the forks of a philosopher, in the order in which to take them.
fn pick_forks(philosopher: usize, count: usize) -> (usize, usize) {
    //: begin
    let left = philosopher;
    let right = (philosopher + 1) % count;
    (left.min(right), left.max(right))
    //: end
}
