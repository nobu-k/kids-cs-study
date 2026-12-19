/// Returns for each visit how many there were less than 60 minutes ago, with itself.
fn visits_in_last_hour(times: &[u32]) -> Vec<usize> {
    //: begin
    let mut recent = VecDeque::new();
    let mut counts = Vec::new();
    for &now in times {
        recent.push_back(now);
        while now - recent[0] >= 60 {
            recent.pop_front();
        }
        counts.push(recent.len());
    }
    counts
    //: end
}
