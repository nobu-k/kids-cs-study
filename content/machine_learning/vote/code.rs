/// Returns the most frequent label among the k nearest examples.
fn vote(examples: &[Example], x: f64, y: f64, k: usize) -> char {
    //: begin
    let distance = |other: &Example| (other.x - x).powi(2) + (other.y - y).powi(2);
    let mut ordered = examples.to_vec();
    ordered.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
    ordered.truncate(k);
    let count = |label: char| ordered.iter().filter(|other| other.label == label).count();
    ordered
        .iter()
        .map(|other| other.label)
        .max_by_key(|&label| count(label))
        .unwrap()
    //: end
}
