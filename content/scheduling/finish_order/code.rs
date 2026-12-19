/// Returns the numbers of the tasks in the order in which they finish.
fn finish_order(times: &[i64]) -> Vec<usize> {
    let mut levels: [Vec<(usize, i64)>; 3] = Default::default();
    levels[0] = times.iter().copied().enumerate().collect();
    let mut finished = Vec::new();
    //: bug
    // TODO: run one task after the other
    //: begin
    while let Some(level) = (0..3).find(|&i| !levels[i].is_empty()) {
        let (task, time) = levels[level].remove(0);
        let time = time - (1 << level);
        if time <= 0 {
            finished.push(task);
        } else {
            levels[(level + 1).min(2)].push((task, time));
        }
    }
    //: end
    finished
}
