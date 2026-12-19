#[track_caller]
fn check(numbers: &[u64], total: u64, expected: &[&[u64]]) {
    let what = format!("choose_numbers(&{numbers:?}, {total})");
    let expected: Vec<Vec<u64>> = expected.iter().map(|way| way.to_vec()).collect();
    check_equal(&what, choose_numbers(numbers, total), expected);
}

fn test_a_single_number() {
    check(&[5], 5, &[&[5]]);
}

fn test_the_example() {
    check(&[1, 2, 3, 4], 5, &[&[1, 4], &[2, 3]]);
}

fn test_different_lengths() {
    check(&[1, 2, 3, 6], 6, &[&[1, 2, 3], &[6]]);
}

fn test_no_way() {
    check(&[2, 4, 6], 5, &[]);
}

fn main() {
    run_tests![
        test_a_single_number,
        test_the_example,
        test_different_lengths,
        test_no_way,
    ];
}
