/// Makes all processes ready that have slept long enough.
fn wake_up(processes: &mut [Process], now: u64) {
    //: begin
    for process in processes {
        if let State::Sleeping { wake_at } = process.state
            && wake_at <= now
        {
            process.state = State::Ready;
        }
    }
    //: end
}
