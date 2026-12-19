/// Returns the versions that a running transaction may still see.
fn vacuum(versions: &[(u64, i64)], oldest: u64) -> Vec<(u64, i64)> {
    //: begin
    let is_past = |(written, _): &(u64, i64)| *written <= oldest;
    let first = versions.iter().rposition(is_past).unwrap_or(0);
    versions[first..].to_vec()
    //: end
}
