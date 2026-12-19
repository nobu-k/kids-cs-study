use std::collections::HashSet;

/// Returns how many numbers are in both lists.
fn visited_both(first: &[u64], second: &[u64]) -> usize {
    //: bug
    let mut count = 0;
    for visitor in first {
        if second.contains(visitor) {
            count += 1;
        }
    }
    count
    //: begin
    let known: HashSet<u64> = second.iter().copied().collect();
    let mut count = 0;
    for visitor in first {
        if known.contains(visitor) {
            count += 1;
        }
    }
    count
    //: end
}
