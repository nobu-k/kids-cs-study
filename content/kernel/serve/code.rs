/// Does what a process has asked for.
fn serve(process: &mut Process, call: Call, now: u64, output: &mut Vec<i64>) {
    //: begin
    match call {
        Call::Print => output.push(process.value),
        Call::Sleep(time) => {
            process.state = State::Sleeping {
                wake_at: now + time,
            }
        }
        Call::Exit => process.state = State::Ended,
    }
    //: end
}
