/// Returns how many interrupts are necessary for all packets.
fn count_interrupts(times: &[u64], wait: u64) -> usize {
    let mut count = 0;
    let mut end = 0;
    //: bug
    // TODO: write your code here
    //: begin
    for &time in times {
        if count == 0 || time >= end {
            count += 1;
            end = time + wait;
        }
    }
    //: end
    count
}
