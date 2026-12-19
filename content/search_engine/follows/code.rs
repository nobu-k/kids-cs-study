/// Returns the places of the first word directly before the second one.
fn follows(first: &[usize], second: &[usize]) -> Vec<usize> {
    //: begin
    let is_phrase = |&place: &usize| second.contains(&(place + 1));
    first.iter().copied().filter(is_phrase).collect()
    //: end
}
