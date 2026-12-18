/// Finds for each number the first one after it that is greater. Returns the
/// answer, or `None`, for each position.
fn next_greater(numbers: &[i32]) -> Vec<Option<i32>> {
    //: begin
    let mut result = vec![None; numbers.len()];
    let mut waiting = Stack::new();
    for i in 0..numbers.len() {
        while let Some(&position) = waiting.peek()
            && numbers[position] < numbers[i]
        {
            result[position] = Some(numbers[i]);
            waiting.pop();
        }
        waiting.push(i);
    }
    result
    //: end
}
