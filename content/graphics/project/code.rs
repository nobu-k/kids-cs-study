/// Returns the position of a point in space on the screen.
fn project(x: f64, y: f64, z: f64, zoom: f64) -> (f64, f64) {
    //: begin
    (zoom * x / z, zoom * y / z)
    //: end
}
