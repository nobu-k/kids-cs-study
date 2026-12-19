#[track_caller]
fn check(sizes: &[u64], shrink: &[Vec<u64>], expected: Vec<usize>) {
    let what = format!("best_order(&{sizes:?}, &{shrink:?})");
    check_equal(&what, best_order(sizes, shrink), expected);
}

fn test_orders_products_and_a_customer() {
    check(
        &[1000000, 1000, 1],
        &[vec![1, 1000, 100000], vec![1000, 1, 1], vec![100000, 1, 1]],
        vec![0, 2, 1],
    );
}

fn test_two_tables() {
    check(&[10, 20], &[vec![1, 10], vec![10, 1]], vec![0, 1]);
}

fn test_a_chain_of_four_tables() {
    check(
        &[1000, 1000, 1000, 10],
        &[
            vec![1, 1000, 1, 1],
            vec![1000, 1, 1000, 1],
            vec![1, 1000, 1, 1000],
            vec![1, 1, 1000, 1],
        ],
        vec![2, 3, 1, 0],
    );
}

fn test_one_table() {
    check(&[5], &[vec![1]], vec![0]);
}

fn main() {
    run_tests![
        test_orders_products_and_a_customer,
        test_two_tables,
        test_a_chain_of_four_tables,
        test_one_table,
    ];
}
