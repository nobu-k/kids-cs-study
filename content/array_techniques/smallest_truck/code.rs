/// Returns the smallest capacity that delivers all packages within `days` days.
fn smallest_truck(weights: &[u64], days: usize) -> u64 {
    //: begin
    let mut low = *weights.iter().max().expect("at least one package");
    let mut high = weights.iter().sum();
    while low < high {
        let middle = (low + high) / 2;
        if days_needed(weights, middle) <= days {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
    //: end
}
