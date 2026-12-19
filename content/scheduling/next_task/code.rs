/// Returns the index of the task that should run next.
fn next_task(tasks: &[(u32, u32)]) -> usize {
    //: begin
    let values: Vec<u32> = tasks
        .iter()
        .map(|(priority, waiting)| priority + waiting / 10)
        .collect();
    let best = values.iter().max().unwrap();
    values.iter().position(|value| value == best).unwrap()
    //: end
}
