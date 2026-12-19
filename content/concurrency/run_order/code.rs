/// Returns the counter after both threads have done their steps in this order.
fn run_order(order: &[usize]) -> i32 {
    let mut counter = 0;
    let mut register = [0, 0];
    let mut position = [0, 0];
    for &thread in order {
        let step = STEPS[position[thread]];
        position[thread] += 1;
        //: begin
        match step {
            "read" => register[thread] = counter,
            "add" => register[thread] += 1,
            _ => counter = register[thread],
        }
        //: end
    }
    counter
}
