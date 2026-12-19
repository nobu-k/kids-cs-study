/// Returns a position of `wanted` in the sorted slice, or `None` if it is not there.
fn search(numbers: &[i64], wanted: i64) -> Option<usize> {
    search_range(numbers, wanted, 0, numbers.len())
}

/// Searches the positions from `low` up to, but not including, `high`.
fn search_range(numbers: &[i64], wanted: i64, low: usize, high: usize) -> Option<usize> {
    //: begin
    if low == high {
        return None;
    }
    let middle = (low + high) / 2;
    if numbers[middle] == wanted {
        Some(middle)
    } else if numbers[middle] < wanted {
        search_range(numbers, wanted, middle + 1, high)
    } else {
        search_range(numbers, wanted, low, middle)
    }
    //: end
}
