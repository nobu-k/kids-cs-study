#[track_caller]
fn check(width: u64, height: u64, expected: u64) {
    check_equal(
        &format!("largest_tile({width}, {height})"),
        largest_tile(width, height),
        expected,
    );
}

fn test_small_floor() {
    check(12, 8, 4);
}

fn test_the_example() {
    check(1071, 462, 21);
}

fn test_higher_than_wide() {
    check(8, 12, 4);
}

fn test_a_square() {
    check(7, 7, 7);
}

fn test_one_tile_high() {
    check(30, 10, 10);
}

fn test_nothing_in_common() {
    check(9, 8, 1);
}

/// The answer is 6, and nothing between 6 and the height divides both sides.
fn floor_with(digits: usize) -> u64 {
    let size = 10_u64.pow(digits as u32 - 1);
    largest_tile(6 * size, 6 * (size - 1))
}

fn test_many_digits() {
    check_finishes("digits", &[5, 6, 7, 8, 19], floor_with, 6);
}

fn main() {
    run_tests![
        test_small_floor,
        test_the_example,
        test_higher_than_wide,
        test_a_square,
        test_one_tile_high,
        test_nothing_in_common,
        test_many_digits,
    ];
}
