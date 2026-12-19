const SECOND: u64 = 1_000_000_000;

fn square(n: u64) -> u64 {
    n * n
}

fn power_of_two(n: u64) -> u64 {
    2_u64.pow(n as u32)
}

fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

#[track_caller]
fn check(name: &str, steps_for: fn(u64) -> u64, limit: u64, expected: u64) {
    check_equal(
        &format!("the largest n for {name} and {limit} steps"),
        largest_size(steps_for, limit),
        expected,
    );
}

fn test_exactly_the_limit() {
    check("n²", square, 100, 10);
}

fn test_between_two_sizes() {
    check("n²", square, 99, 9);
    check("n²", square, 120, 10);
}

fn test_even_one_element_is_too_much() {
    check("n²", square, 0, 0);
    check("2ⁿ", power_of_two, 1, 0);
}

fn test_quadratic() {
    check("n²", square, SECOND, 31_622);
    check("n²", square, 1000 * SECOND, 1_000_000);
}

fn test_exponential() {
    check("2ⁿ", power_of_two, SECOND, 29);
    check("2ⁿ", power_of_two, 1000 * SECOND, 39);
}

fn test_factorial() {
    check("n!", factorial, SECOND, 12);
    check("n!", factorial, 1000 * SECOND, 14);
}

fn main() {
    run_tests![
        test_exactly_the_limit,
        test_between_two_sizes,
        test_even_one_element_is_too_much,
        test_quadratic,
        test_exponential,
        test_factorial,
    ];
}
