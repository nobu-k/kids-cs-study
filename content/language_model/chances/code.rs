/// Returns the chance for each score. All of them add up to 1.
fn chances(scores: &[f64], temperature: f64) -> Vec<f64> {
    //: begin
    let powers = scores.iter().map(|score| (score / temperature).exp());
    let powers: Vec<f64> = powers.collect();
    let total: f64 = powers.iter().sum();
    powers.iter().map(|power| power / total).collect()
    //: end
}
