/// Returns which program runs in each unit of time, if they take turns.
fn round_robin(durations: &[usize], slice: usize) -> Vec<usize> {
    let mut queue: VecDeque<usize> = (0..durations.len()).collect();
    let mut left = durations.to_vec();
    let mut schedule: Vec<usize> = Vec::new();
    //: bug
    // TODO: let the programs take turns
    //: begin
    while let Some(program) = queue.pop_front() {
        let time = slice.min(left[program]);
        schedule.extend(vec![program; time]);
        left[program] -= time;
        if left[program] > 0 {
            queue.push_back(program);
        }
    }
    //: end
    schedule
}
