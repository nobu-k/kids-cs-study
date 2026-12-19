/// Returns how many days a truck needs that can carry `capacity` per day.
fn days_needed(weights: &[u64], capacity: u64) -> usize {
    //: begin
    let mut days = 0;
    let mut loaded = capacity;
    for &weight in weights {
        if loaded + weight > capacity {
            days += 1;
            loaded = 0;
        }
        loaded += weight;
    }
    days
    //: end
}
