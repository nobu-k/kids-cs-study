/// Returns the index of the next ready process after `last`.
fn choose(processes: &[Process], last: usize) -> Option<usize> {
    //: begin
    let count = processes.len();
    let mut order = (1..=count).map(|distance| (last + distance) % count);
    order.find(|&index| processes[index].state == State::Ready)
    //: end
}
