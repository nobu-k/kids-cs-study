#[track_caller]
fn check(x: f64, y: f64, expected: u8) {
    check_equal(
        &format!("exactly_one({x:?}, {y:?})"),
        exactly_one(x, y),
        expected,
    );
}

fn test_equal_inputs() {
    check(0.0, 0.0, 0);
    check(1.0, 1.0, 0);
}

fn test_different_inputs() {
    check(0.0, 1.0, 1);
    check(1.0, 0.0, 1);
}

fn main() {
    run_tests![test_equal_inputs, test_different_inputs];
}
