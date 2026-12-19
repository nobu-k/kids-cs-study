/// Returns the weights and the bias after learning from one example.
fn learn(weights: &[f64], bias: f64, inputs: &[f64], target: u8) -> (Vec<f64>, f64) {
    //: begin
    let error = target as f64 - fires(weights, bias, inputs) as f64;
    let pairs = weights.iter().zip(inputs);
    let weights = pairs
        .map(|(weight, value)| weight + error * value)
        .collect();
    (weights, bias + error)
    //: end
}
