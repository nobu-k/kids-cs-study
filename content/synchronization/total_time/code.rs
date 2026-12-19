/// Returns how long all phases take, with a barrier after each of them.
fn total_time(phases: &[Vec<u32>]) -> u32 {
    //: begin
    phases.iter().map(|times| times.iter().max().unwrap()).sum()
    //: end
}
