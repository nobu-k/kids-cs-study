/// Returns the newest value that was written at `snapshot` or before.
fn visible(versions: &[(u64, i64)], snapshot: u64) -> Option<i64> {
    //: begin
    let mut past = versions
        .iter()
        .rev()
        .filter(|(written, _)| *written <= snapshot);
    past.next().map(|(_, value)| *value)
    //: end
}
