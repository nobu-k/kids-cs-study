/// Returns 1 if the weighted inputs and the bias add up to more than 0.
fn fires(weights: &[f64], bias: f64, inputs: &[f64]) -> u8 {
    //: begin
    let sum: f64 = weights
        .iter()
        .zip(inputs)
        .map(|(weight, value)| weight * value)
        .sum();
    (sum + bias > 0.0) as u8
    //: end
}
