/// Returns whether nobody else has written these items since the beginning.
fn may_commit(began: u64, writes: &[&str], commits: &[(u64, &str)]) -> bool {
    //: begin
    !commits
        .iter()
        .any(|(time, item)| *time > began && writes.contains(item))
    //: end
}
