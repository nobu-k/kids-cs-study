/// Returns the largest sum of payments without two days in a row.
fn best_shifts(payments: &[u64]) -> u64 {
    //: begin
    // The best sums up to the day before yesterday, and up to yesterday.
    let (mut earlier, mut best) = (0, 0);
    for &payment in payments {
        (earlier, best) = (best, best.max(earlier + payment));
    }
    best
    //: end
}
