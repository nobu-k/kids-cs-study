#[track_caller]
fn check(customers: &[u32], orders: &[u32], expected: Vec<(usize, usize)>) {
    let what = format!("merge_join(&{customers:?}, &{orders:?})");
    check_equal(&what, merge_join(customers, orders), expected);
}

fn test_the_example() {
    check(
        &[1, 2, 4],
        &[1, 1, 3, 4, 4, 5],
        vec![(0, 0), (0, 1), (2, 3), (2, 4)],
    );
}

fn test_nobody_has_ordered() {
    check(&[1, 2], &[], vec![]);
}

fn test_orders_without_a_customer() {
    check(&[5], &[1, 2, 9], vec![]);
}

fn test_one_order_each() {
    check(&[1, 2, 3], &[1, 2, 3], vec![(0, 0), (1, 1), (2, 2)]);
}

fn main() {
    run_tests![
        test_the_example,
        test_nobody_has_ordered,
        test_orders_without_a_customer,
        test_one_order_each,
    ];
}
