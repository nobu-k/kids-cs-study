#[track_caller]
fn check(order: &[usize], capacity: usize, expected: [usize; 2]) {
    let what = format!("count_waits(&{order:?}, {capacity})");
    check_equal(&what, count_waits(order, capacity), expected);
}

fn test_the_buffer_is_empty() {
    check(&[1, 1, 0, 1], 3, [0, 2]);
}

fn test_the_buffer_is_full() {
    check(&[0, 0, 0, 1, 0], 2, [1, 0]);
}

fn test_a_larger_buffer() {
    let order = [0, 0, 0, 0, 1, 1, 1, 1];
    check(&order, 1, [3, 3]);
    check(&order, 2, [2, 2]);
    check(&order, 4, [0, 0]);
}

fn main() {
    run_tests![
        test_the_buffer_is_empty,
        test_the_buffer_is_full,
        test_a_larger_buffer,
    ];
}
