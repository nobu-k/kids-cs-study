/// Sorts `numbers` in place.
fn quicksort(numbers: &mut [u64]) {
    sort_range(numbers, 0, numbers.len());
}

/// Sorts the positions from `low` up to, but not including, `high`.
fn sort_range(numbers: &mut [u64], low: usize, high: usize) {
    //: begin
    if high - low < 2 {
        return;
    }
    let (start, end) = partition(numbers, low, high);
    sort_range(numbers, low, start);
    sort_range(numbers, end, high);
    //: end
}
