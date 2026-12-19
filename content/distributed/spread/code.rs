/// Returns the computers that know the news after one round.
fn spread(informed: &HashSet<usize>, calls: &[usize]) -> HashSet<usize> {
    //: begin
    let mut result = informed.clone();
    result.extend(informed.iter().map(|&computer| calls[computer]));
    result
    //: end
}
