/// Returns the largest n for which `steps_for(n)` is not more than `limit`.
fn largest_size(steps_for: fn(u64) -> u64, limit: u64) -> u64 {
    //: begin
    let mut n = 0;
    while steps_for(n + 1) <= limit {
        n += 1;
    }
    n
    //: end
}
