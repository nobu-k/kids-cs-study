/// Returns a and b after a small step downhill.
fn improve(points: &[(f64, f64)], a: f64, b: f64, rate: f64) -> (f64, f64) {
    let (mut slope_a, mut slope_b) = (0.0, 0.0);
    let count = points.len() as f64;
    //: begin
    for (x, y) in points {
        let error = a * x + b - y;
        slope_a += 2.0 * error * x / count;
        slope_b += 2.0 * error / count;
    }
    (a - rate * slope_a, b - rate * slope_b)
    //: end
}
