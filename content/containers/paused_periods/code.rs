/// Returns in how many periods there was more to do than allowed.
fn paused_periods(work: &[u32], quota: u32) -> usize {
    let mut left = 0;
    let mut paused = 0;
    //: bug
    // TODO: write your code here
    //: begin
    for new in work {
        left += new;
        if left > quota {
            paused += 1;
        }
        left = left.saturating_sub(quota);
    }
    //: end
    paused
}
