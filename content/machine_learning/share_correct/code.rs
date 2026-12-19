/// Returns the share of the answers that are right, from 0 to 1.
fn share_correct(answers: &[char], labels: &[char]) -> f64 {
    //: begin
    let correct = answers.iter().zip(labels).filter(|(a, b)| a == b).count();
    correct as f64 / answers.len() as f64
    //: end
}
