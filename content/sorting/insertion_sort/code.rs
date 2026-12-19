/// Sorts `numbers` in place.
fn insertion_sort(numbers: &mut [u64]) {
    //: begin
    for i in 1..numbers.len() {
        let number = numbers[i];
        let mut gap = i;
        while gap > 0 && numbers[gap - 1] > number {
            numbers[gap] = numbers[gap - 1];
            gap -= 1;
        }
        numbers[gap] = number;
    }
    //: end
}
