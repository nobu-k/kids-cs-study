/// Inserts `value` at the index `position`.
fn insert_at(numbers: &mut Vec<i64>, position: usize, value: i64) {
    //: bug
    numbers.push(value);
    for i in position..numbers.len() - 1 {
        numbers[i + 1] = numbers[i];
    }
    numbers[position] = value;
    //: begin
    numbers.push(value);
    for i in (position..numbers.len() - 1).rev() {
        numbers[i + 1] = numbers[i];
    }
    numbers[position] = value;
    //: end
}
