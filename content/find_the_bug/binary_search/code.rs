/// Returns the index of `wanted` in the sorted slice, or `None` if it is not there.
fn binary_search(numbers: &[i64], wanted: i64) -> Option<usize> {
    //: bug
    let mut start = 0;
    let mut end = numbers.len();
    while end - start > 1 {
        let middle = (start + end) / 2;
        if numbers[middle] == wanted {
            return Some(middle);
        }
        if numbers[middle] < wanted {
            start = middle + 1;
        } else {
            end = middle;
        }
    }
    None
    //: begin
    let mut start = 0;
    let mut end = numbers.len();
    while end - start > 0 {
        let middle = (start + end) / 2;
        if numbers[middle] == wanted {
            return Some(middle);
        }
        if numbers[middle] < wanted {
            start = middle + 1;
        } else {
            end = middle;
        }
    }
    None
    //: end
}
