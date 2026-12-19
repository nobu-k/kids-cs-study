/// Returns how bright a surface is, from 0 to 1.
fn brightness(normal: Vector, light: Vector) -> f64 {
    //: begin
    let sum = normal.0 * light.0 + normal.1 * light.1 + normal.2 * light.2;
    sum.max(0.0)
    //: end
}
