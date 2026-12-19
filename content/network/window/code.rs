/// Returns the packets that may be on their way now.
fn window(confirmed: &[usize], size: usize, count: usize) -> Vec<usize> {
    //: begin
    let mut start = 0;
    while confirmed.contains(&start) {
        start += 1;
    }
    let end = count.min(start + size);
    (start..end)
        .filter(|number| !confirmed.contains(number))
        .collect()
    //: end
}
