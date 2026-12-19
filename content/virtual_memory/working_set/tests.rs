#[track_caller]
fn check(pages: &[u32], window: usize, expected: usize) {
    let what = format!("working_set(&{pages:?}, {window:?})");
    check_equal(&what, working_set(pages, window), expected);
}

fn test_two_phases() {
    check(&[1, 2, 1, 2, 1, 7, 8, 9, 7, 8, 9], 4, 4);
}

fn test_always_the_same_page() {
    check(&[3, 3, 3, 3], 2, 1);
}

fn test_a_long_way() {
    check(&[1, 2, 3, 4, 5, 6], 3, 3);
}

fn test_fewer_accesses_than_the_window() {
    check(&[1, 2], 10, 2);
}

fn test_nothing() {
    check(&[], 3, 0);
}

fn main() {
    run_tests![
        test_two_phases,
        test_always_the_same_page,
        test_a_long_way,
        test_fewer_accesses_than_the_window,
        test_nothing,
    ];
}
