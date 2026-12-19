/// Sends a packet until it is confirmed. Returns how often it was sent.
fn count_sends(mut wire: impl FnMut() -> bool) -> usize {
    //: begin
    let mut count = 1;
    while !(wire() && wire()) {
        count += 1;
    }
    count
    //: end
}
