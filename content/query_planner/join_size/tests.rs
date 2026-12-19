#[track_caller]
fn check(left: u64, right: u64, left_values: u64, right_values: u64, expected: u64) {
    let what = format!("join_size({left:?}, {right:?}, {left_values:?}, {right_values:?})");
    check_equal(
        &what,
        join_size(left, right, left_values, right_values),
        expected,
    );
}

fn test_orders_and_customers() {
    check(1000, 100, 100, 100, 1000);
}

fn test_not_every_customer_has_ordered() {
    check(1000, 100, 40, 100, 1000);
}

fn test_two_large_tables() {
    check(1000000, 1000000, 10, 20, 50000000000);
}

fn test_a_key_on_both_sides() {
    check(500, 500, 500, 500, 500);
}

fn main() {
    run_tests![
        test_orders_and_customers,
        test_not_every_customer_has_ordered,
        test_two_large_tables,
        test_a_key_on_both_sides,
    ];
}
