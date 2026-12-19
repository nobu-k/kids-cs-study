/// Returns in how many ways you can climb `steps` steps, taking one or two at a time.
fn climb_stairs(steps: usize) -> u64 {
    //: begin
    let mut ways = vec![1, 1];
    for i in 2..=steps {
        ways.push(ways[i - 1] + ways[i - 2]);
    }
    ways[steps]
    //: end
}
