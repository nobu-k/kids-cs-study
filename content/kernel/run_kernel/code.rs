/// Runs all processes until they have ended. Returns what they have printed.
fn run_kernel(processes: &mut [Process]) -> Vec<i64> {
    let mut output = Vec::new();
    let mut now = 0;
    let mut last = processes.len() - 1;
    while processes
        .iter()
        .any(|process| process.state != State::Ended)
        && now < 1000
    {
        wake_up(processes, now);
        //: bug
        // TODO: write your code here
        //: begin
        if let Some(index) = choose(processes, last) {
            last = index;
            if let Some(call) = run_slice(&mut processes[index], 4) {
                serve(&mut processes[index], call, now, &mut output);
            }
        }
        //: end
        now += 1;
    }
    output
}
