/// Returns the numbers of the programs, the one with the shortest duration first.
fn shortest_first(durations: &[usize]) -> Vec<usize> {
    //: begin
    let mut programs: Vec<usize> = (0..durations.len()).collect();
    programs.sort_by_key(|&program| durations[program]);
    programs
    //: end
}
