/// Returns a sorted vector with the same numbers, which are all less than `limit`.
fn counting_sort(numbers: &[u64], limit: usize) -> Vec<u64> {
    //: begin
    let mut counts = vec![0; limit];
    for &number in numbers {
        counts[number as usize] += 1;
    }
    let mut result = Vec::with_capacity(numbers.len());
    for number in 0..limit {
        for _ in 0..counts[number] {
            result.push(number as u64);
        }
    }
    result
    //: end
}
