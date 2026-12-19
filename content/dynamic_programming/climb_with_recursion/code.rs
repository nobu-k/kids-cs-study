/// Returns in how many ways you can climb `steps` steps, taking one or two at a time.
fn climb_with_recursion(steps: usize) -> u64 {
    //: begin
    if steps < 2 {
        return 1;
    }
    climb_with_recursion(steps - 1) + climb_with_recursion(steps - 2)
    //: end
}
