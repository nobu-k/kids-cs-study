/// Removes each element of `numbers` that is equal to `value`.
fn remove_all(numbers: &mut Vec<i64>, value: i64) {
    //: bug
    let mut i = 0;
    while i < numbers.len() {
        if numbers[i] == value {
            numbers.remove(i);
        }
        i += 1;
    }
    //: begin
    let mut i = 0;
    while i < numbers.len() {
        if numbers[i] == value {
            numbers.remove(i);
        } else {
            i += 1;
        }
    }
    //: end
}
