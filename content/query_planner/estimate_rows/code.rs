/// Estimates the number of rows between `low` and `high`.
fn estimate_rows(counts: &[f64], first: f64, width: f64, low: f64, high: f64) -> f64 {
    let mut rows = 0.0;
    for (i, count) in counts.iter().enumerate() {
        let start = first + i as f64 * width;
        //: begin
        let part = high.min(start + width) - low.max(start);
        if part > 0.0 {
            rows += count * part / width;
        }
        //: end
    }
    rows
}
