/// Returns the label of the example that is closest to (x, y).
fn nearest(examples: &[Example], x: f64, y: f64) -> char {
    //: begin
    let distance = |other: &Example| (other.x - x).powi(2) + (other.y - y).powi(2);
    let closest = examples
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)));
    closest.unwrap().label
    //: end
}
