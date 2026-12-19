#[track_caller]
fn check(items: &[i32], expected: &[&[i32]]) {
    let mut result = subsets(items);
    result.sort();
    let expected: Vec<Vec<i32>> = expected.iter().map(|part| part.to_vec()).collect();
    check_equal(&format!("subsets(&{items:?}), sorted"), result, expected);
}

fn test_one_item() {
    check(&[5], &[&[], &[5]]);
}

fn test_two_items() {
    check(&[1, 2], &[&[], &[1], &[1, 2], &[2]]);
}

fn test_three_items() {
    check(
        &[1, 2, 3],
        &[
            &[],
            &[1],
            &[1, 2],
            &[1, 2, 3],
            &[1, 3],
            &[2],
            &[2, 3],
            &[3],
        ],
    );
}

fn test_no_items() {
    check(&[], &[&[]]);
}

fn test_the_order_inside() {
    check(&[3, 1], &[&[], &[1], &[3], &[3, 1]]);
}

fn test_ten_items() {
    let items: Vec<i32> = (0..10).collect();
    let mut result = subsets(&items);
    check_equal("the number of subsets of 10 items", result.len(), 1024);
    result.sort();
    result.dedup();
    check_equal("how many of them are different", result.len(), 1024);
}

fn main() {
    run_tests![
        test_one_item,
        test_two_items,
        test_three_items,
        test_no_items,
        test_the_order_inside,
        test_ten_items,
    ];
}
