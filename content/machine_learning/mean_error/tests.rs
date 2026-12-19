#[track_caller]
fn check(points: &[(f64, f64)], a: f64, b: f64, expected: f64) {
    let what = format!("mean_error(&{points:?}, {a:?}, {b:?})");
    check_close(&what, mean_error(points, a, b), expected);
}

fn test_the_example() {
    check(&[(1.0, 4.0), (2.0, 2.0)], 2.0, 1.0, 5.0);
}

fn test_a_perfect_line() {
    check(&[(0.0, 1.0), (1.0, 3.0), (5.0, 11.0)], 2.0, 1.0, 0.0);
}

fn test_errors_in_both_directions() {
    check(&[(0.0, 5.0), (0.0, -5.0)], 0.0, 0.0, 25.0);
}

fn main() {
    run_tests![
        test_the_example,
        test_a_perfect_line,
        test_errors_in_both_directions,
    ];
}
