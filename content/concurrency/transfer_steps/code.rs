/// Returns the steps that lock both accounts and unlock them again.
fn transfer_steps(source: usize, target: usize) -> Vec<Step> {
    //: begin
    let first = source.min(target);
    let second = source.max(target);
    vec![
        ("lock", first),
        ("lock", second),
        ("unlock", second),
        ("unlock", first),
    ]
    //: end
}
