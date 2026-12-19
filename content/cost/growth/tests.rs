#[track_caller]
fn check(steps: u64, doubled: u64, expected: &str) {
    check_equal(
        &format!("growth({steps}, {doubled})"),
        growth(steps, doubled),
        expected,
    );
}

fn test_constant() {
    check(5, 5, "O(1)");
}

fn test_logarithmic() {
    check(10, 11, "O(log n)");
    check(60, 66, "O(log n)");
}

fn test_linear() {
    check(1000, 2000, "O(n)");
    check(10, 20, "O(n)");
}

fn test_linear_with_some_steps_at_the_beginning() {
    check(310, 610, "O(n)");
}

fn test_quadratic() {
    check(100, 400, "O(n²)");
    check(4950, 19900, "O(n²)");
}

fn test_the_borders() {
    check(100, 149, "O(log n)");
    check(100, 150, "O(n)");
    check(100, 299, "O(n)");
    check(100, 300, "O(n²)");
}

fn main() {
    run_tests![
        test_constant,
        test_logarithmic,
        test_linear,
        test_linear_with_some_steps_at_the_beginning,
        test_quadratic,
        test_the_borders,
    ];
}
