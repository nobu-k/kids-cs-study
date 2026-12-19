/// Returns the best value for `capacity` if there is one more item. `previous` has the
/// best values without this item, for each capacity.
fn best_with_item(previous: &[u32], capacity: usize, weight: usize, value: u32) -> u32 {
    //: begin
    let mut best = previous[capacity];
    if weight <= capacity {
        best = best.max(value + previous[capacity - weight]);
    }
    best
    //: end
}
