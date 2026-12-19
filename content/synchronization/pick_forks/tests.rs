#[track_caller]
fn check(philosopher: usize, count: usize, expected: (usize, usize)) {
    let what = format!("pick_forks({philosopher:?}, {count:?})");
    check_equal(&what, pick_forks(philosopher, count), expected);
}

fn test_the_first_ones() {
    check(0, 5, (0, 1));
    check(1, 5, (1, 2));
    check(2, 5, (2, 3));
}

fn test_the_last_one() {
    check(4, 5, (0, 4));
}

fn test_two_philosophers() {
    check(0, 2, (0, 1));
    check(1, 2, (0, 1));
}

fn main() {
    run_tests![
        test_the_first_ones,
        test_the_last_one,
        test_two_philosophers,
    ];
}
