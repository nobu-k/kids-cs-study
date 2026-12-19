/// Returns the tasks of the next turns. Each weight divides 12.
fn fair_turns(weights: &[u32], count: usize) -> Vec<usize> {
    let mut used = vec![0; weights.len()];
    let mut turns = Vec::new();
    for _ in 0..count {
        //: bug
        let task = 0;
        used[task] += 1;
        //: begin
        let least = used.iter().min().unwrap();
        let task = used.iter().position(|time| time == least).unwrap();
        used[task] += 12 / weights[task];
        //: end
        turns.push(task);
    }
    turns
}
