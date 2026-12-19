#[track_caller]
fn check(weights: &[u64], capacity: u64, expected: usize) {
    check_equal(
        &format!("days_needed(&{weights:?}, {capacity})"),
        days_needed(weights, capacity),
        expected,
    );
}

fn test_three_days() {
    check(&[3, 2, 2, 4, 1, 4], 6, 3);
}

fn test_a_smaller_truck() {
    check(&[3, 2, 2, 4, 1, 4], 5, 4);
}

fn test_everything_fits() {
    check(&[3, 2, 2], 100, 1);
}

fn test_exactly_full() {
    check(&[4, 4, 4], 8, 2);
}

fn test_one_package_per_day() {
    check(&[5, 5, 5], 5, 3);
}

fn test_the_order_stays() {
    // 1 and 3 would fit together, but there is a 4 in between.
    check(&[3, 4, 1], 4, 3);
}

fn test_no_packages() {
    check(&[], 5, 0);
}

fn main() {
    run_tests![
        test_three_days,
        test_a_smaller_truck,
        test_everything_fits,
        test_exactly_full,
        test_one_package_per_day,
        test_the_order_stays,
        test_no_packages,
    ];
}
