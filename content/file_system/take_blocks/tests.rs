#[track_caller]
fn check(used: &[bool], count: usize, expected: Option<Vec<usize>>) {
    let what = format!("take_blocks(&{used:?}, {count:?})");
    check_equal(&what, take_blocks(used, count), expected);
}

fn test_three_blocks() {
    check(
        &[true, true, false, true, false, false, true, false],
        3,
        Some(vec![2, 4, 5]),
    );
}

fn test_exactly_enough() {
    check(&[false, true, false], 2, Some(vec![0, 2]));
}

fn test_not_enough() {
    check(&[false, true, false], 3, None);
}

fn test_an_empty_file() {
    check(&[true], 0, Some(vec![]));
}

fn main() {
    run_tests![
        test_three_blocks,
        test_exactly_enough,
        test_not_enough,
        test_an_empty_file,
    ];
}
