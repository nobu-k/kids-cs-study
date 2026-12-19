/// Returns the task that has the ticket with this number.
fn draw(tickets: &[u32], mut number: u32) -> usize {
    //: begin
    let mut task = 0;
    while number >= tickets[task] {
        number -= tickets[task];
        task += 1;
    }
    task
    //: end
}
