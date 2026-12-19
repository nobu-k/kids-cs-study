/// Returns the number that a process has inside of its container.
fn number_inside(processes: &[(u32, &str)], wanted: u32) -> usize {
    //: begin
    let container = processes
        .iter()
        .find(|(number, _)| *number == wanted)
        .unwrap()
        .1;
    let is_before = |process: &&(u32, &str)| process.0 <= wanted && process.1 == container;
    processes.iter().filter(is_before).count()
    //: end
}
