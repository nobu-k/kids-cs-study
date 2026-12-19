/// Returns the number of packets to send in the next round.
fn next_speed(speed: usize, lost: bool) -> usize {
    //: begin
    if lost { (speed / 2).max(1) } else { speed + 1 }
    //: end
}
