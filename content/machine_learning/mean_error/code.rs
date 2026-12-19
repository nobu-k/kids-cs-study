/// Returns the average of the squared errors of the line a * x + b.
fn mean_error(points: &[(f64, f64)], a: f64, b: f64) -> f64 {
    //: begin
    let sum: f64 = points.iter().map(|(x, y)| (a * x + b - y).powi(2)).sum();
    sum / points.len() as f64
    //: end
}
