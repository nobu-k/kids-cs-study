/// Returns the round in which the point (x, y) escapes, or the limit.
fn escape_time(x: f64, y: f64, limit: usize) -> usize {
    //: begin
    let (mut a, mut b) = (0.0, 0.0);
    for i in 1..=limit {
        (a, b) = (a * a - b * b + x, 2.0 * a * b + y);
        if a * a + b * b > 4.0 {
            return i;
        }
    }
    limit
    //: end
}
