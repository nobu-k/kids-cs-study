#[track_caller]
fn check(numbers: &[i64], expected: i64) {
    check_equal(&format!("largest({numbers:?})"), largest(numbers), expected);
}

fn test_in_the_middle() {
    check(&[3, 9, 4], 9);
}

fn test_at_the_beginning() {
    check(&[8, 2, 5], 8);
}

fn test_at_the_end() {
    check(&[1, 2, 7], 7);
}

fn test_one_number() {
    check(&[6], 6);
}

fn test_negative_numbers() {
    check(&[-4, -2, -9], -2);
}

fn main() {
    run_tests![
        test_in_the_middle,
        test_at_the_beginning,
        test_at_the_end,
        test_one_number,
        test_negative_numbers,
    ];
}
