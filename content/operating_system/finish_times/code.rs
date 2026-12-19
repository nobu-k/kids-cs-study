/// Returns when each program has finished if they run one after the other.
fn finish_times(durations: &[usize]) -> Vec<usize> {
    //: begin
    let mut time = 0;
    let mut result = Vec::new();
    for duration in durations {
        time += duration;
        result.push(time);
    }
    result
    //: end
}
