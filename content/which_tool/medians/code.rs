/// Returns the median after each of the numbers.
fn medians(numbers: &[i64]) -> Vec<i64> {
    //: begin
    let mut lower = BinaryHeap::new();
    let mut upper = BinaryHeap::new();
    let mut result = Vec::new();
    for &number in numbers {
        lower.push(number);
        upper.extend(lower.pop().map(Reverse));
        if upper.len() > lower.len() {
            lower.extend(upper.pop().map(|Reverse(smallest)| smallest));
        }
        result.extend(lower.peek());
    }
    result
    //: end
}
