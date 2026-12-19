#[track_caller]
fn check(inputs: &[f64], expected: u8) {
    let what = format!("fires(&[2.0, 3.0, -5.0], -1.0, &{inputs:?})");
    check_equal(&what, fires(&[2.0, 3.0, -5.0], -1.0, inputs), expected);
}

fn test_a_sunny_day() {
    check(&[1.0, 0.0, 0.0], 1);
}

fn test_rain() {
    check(&[0.0, 0.0, 1.0], 0);
    check(&[1.0, 1.0, 1.0], 0);
}

fn test_nothing_at_all() {
    check(&[0.0, 0.0, 0.0], 0);
}

fn test_exactly_zero_is_not_enough() {
    let result = fires(&[1.0, 1.0], -2.0, &[1.0, 1.0]);
    check_equal("fires(&[1.0, 1.0], -2.0, &[1.0, 1.0])", result, 0);
}

fn main() {
    run_tests![
        test_a_sunny_day,
        test_rain,
        test_nothing_at_all,
        test_exactly_zero_is_not_enough,
    ];
}
