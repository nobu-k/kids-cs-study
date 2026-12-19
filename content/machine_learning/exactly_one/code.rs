/// Returns 1 if exactly one of both inputs is 1. Uses only neurons.
fn exactly_one(x: f64, y: f64) -> u8 {
    //: begin
    let at_least_one = fires(&[1.0, 1.0], -0.5, &[x, y]);
    let both = fires(&[1.0, 1.0], -1.5, &[x, y]);
    fires(&[1.0, -1.0], -0.5, &[at_least_one as f64, both as f64])
    //: end
}
