/// Returns the lost blocks, and those that belong to several files.
fn check_disk(used: &[bool], files: &[Vec<usize>]) -> (Vec<usize>, Vec<usize>) {
    //: begin
    let mut counts = vec![0; used.len()];
    for block in files.iter().flatten() {
        counts[*block] += 1;
    }
    let lost = (0..used.len())
        .filter(|&b| used[b] && counts[b] == 0)
        .collect();
    let shared = (0..used.len()).filter(|&b| counts[b] > 1).collect();
    (lost, shared)
    //: end
}
