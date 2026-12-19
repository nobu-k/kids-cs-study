/// Runs a process until its time is over, or until it makes a system call.
fn run_slice(process: &mut Process, slice: usize) -> Option<Call> {
    //: begin
    for _ in 0..slice {
        let call = step(process);
        if call.is_some() {
            return call;
        }
    }
    None
    //: end
}
