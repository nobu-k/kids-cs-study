/// Returns the average of the values. The better the key fits, the more a value counts.
fn attention(question: &[f64], keys: &[Vec<f64>], values: &[f64]) -> f64 {
    //: begin
    let score = |key: &Vec<f64>| question.iter().zip(key).map(|(a, b)| a * b).sum();
    let scores: Vec<f64> = keys.iter().map(score).collect();
    let chances = chances(&scores, 1.0);
    chances
        .iter()
        .zip(values)
        .map(|(chance, value)| chance * value)
        .sum()
    //: end
}
