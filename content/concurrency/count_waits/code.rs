/// Returns how often the producer and the consumer had to wait.
fn count_waits(order: &[usize], capacity: usize) -> [usize; 2] {
    let mut waits = [0, 0];
    //: bug
    // TODO: go through the turns
    //: begin
    let mut size = 0;
    for &thread in order {
        if thread == 0 && size < capacity {
            size += 1;
        } else if thread == 1 && size > 0 {
            size -= 1;
        } else {
            waits[thread] += 1;
        }
    }
    //: end
    waits
}
