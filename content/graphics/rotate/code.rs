/// Returns the point after a turn around (0, 0).
fn rotate(x: f64, y: f64, angle: f64) -> (f64, f64) {
    //: begin
    let (sine, cosine) = angle.sin_cos();
    (x * cosine - y * sine, x * sine + y * cosine)
    //: end
}
