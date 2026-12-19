type Vector = (f64, f64, f64);

/// Returns how far a ray goes until it hits the ball.
fn hit_ball(direction: Vector, center: Vector, radius: f64) -> Option<f64> {
    let ((dx, dy, dz), (x, y, z)) = (direction, center);
    //: begin
    let b = dx * x + dy * y + dz * z;
    let c = x * x + y * y + z * z - radius * radius;
    if b * b - c < 0.0 {
        return None;
    }
    Some(b - (b * b - c).sqrt())
    //: end
}
