/// Returns the numbers in the order of one digit.
///
/// `power` is 1 for the ones, 10 for the tens, and so on. Numbers with the same
/// digit stay in the same order.
fn sort_by_digit(numbers: &[u64], power: u64) -> Vec<u64> {
    //: begin
    let mut buckets = vec![Vec::new(); 10];
    for &number in numbers {
        buckets[(number / power % 10) as usize].push(number);
    }
    buckets.concat()
    //: end
}

/// Returns a sorted vector with the same numbers.
fn radix_sort(numbers: &[u64]) -> Vec<u64> {
    let largest = numbers.iter().copied().max().unwrap_or(0);
    let mut result = numbers.to_vec();
    let mut power = 1;
    while largest / power > 0 {
        result = sort_by_digit(&result, power);
        power *= 10;
    }
    result
}
