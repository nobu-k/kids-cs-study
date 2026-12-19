/// Returns the times of the signals that are real presses.
fn key_presses(times: &[u64], quiet: u64) -> Vec<u64> {
    //: begin
    let mut presses: Vec<u64> = Vec::new();
    for &time in times {
        if presses.last().is_none_or(|last| time - last >= quiet) {
            presses.push(time);
        }
    }
    presses
    //: end
}
