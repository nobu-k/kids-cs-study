fn sorted(a: usize, b: usize) -> Vec<Vec<usize>> {
    let mut result = all_orders(a, b);
    result.sort();
    result
}

fn test_one_step_each() {
    check_equal(
        "all_orders(1, 1), sorted",
        sorted(1, 1),
        vec![vec![0, 1], vec![1, 0]],
    );
}

fn test_two_steps_each() {
    let expected = [
        [0, 0, 1, 1],
        [0, 1, 0, 1],
        [0, 1, 1, 0],
        [1, 0, 0, 1],
        [1, 0, 1, 0],
        [1, 1, 0, 0],
    ];
    let expected: Vec<Vec<usize>> = expected.iter().map(|order| order.to_vec()).collect();
    check_equal("all_orders(2, 2), sorted", sorted(2, 2), expected);
}

fn test_a_single_thread() {
    check_equal("all_orders(3, 0)", all_orders(3, 0), vec![vec![0, 0, 0]]);
}

fn test_the_number_grows_fast() {
    check_equal("all_orders(3, 3).len()", all_orders(3, 3).len(), 20);
    check_equal("all_orders(6, 6).len()", all_orders(6, 6).len(), 924);
}

fn main() {
    run_tests![
        test_one_step_each,
        test_two_steps_each,
        test_a_single_thread,
        test_the_number_grows_fast,
    ];
}
