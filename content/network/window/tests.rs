#[track_caller]
fn check(confirmed: &[usize], size: usize, count: usize, expected: &[usize]) {
    let what = format!("window(&{confirmed:?}, {size}, {count})");
    check_equal(&what, window(confirmed, size, count), expected.to_vec());
}

fn test_at_the_beginning() {
    check(&[], 4, 9, &[0, 1, 2, 3]);
}

fn test_the_example() {
    check(&[0, 1, 3], 4, 9, &[2, 4, 5]);
}

fn test_the_window_moves_far() {
    check(&[0, 1, 3, 4, 5, 2], 4, 9, &[6, 7, 8]);
}

fn test_the_end() {
    check(&[0, 1, 2], 4, 5, &[3, 4]);
    check(&[0, 1, 2], 4, 3, &[]);
}

fn main() {
    run_tests![
        test_at_the_beginning,
        test_the_example,
        test_the_window_moves_far,
        test_the_end,
    ];
}
