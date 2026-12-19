/// Returns how many tasks (time, deadline) finish too late.
fn missed(tasks: &[(u32, u32)]) -> usize {
    //: begin
    let mut tasks = tasks.to_vec();
    tasks.sort_by_key(|&(_, deadline)| deadline);
    let mut now = 0;
    let mut count = 0;
    for (time, deadline) in tasks {
        now += time;
        count += usize::from(now > deadline);
    }
    count
    //: end
}
