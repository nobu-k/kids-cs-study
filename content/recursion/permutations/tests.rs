#[track_caller]
fn check(items: &[i32], expected: &[&[i32]]) {
    let mut result = permutations(items);
    result.sort();
    let expected: Vec<Vec<i32>> = expected.iter().map(|part| part.to_vec()).collect();
    check_equal(
        &format!("permutations(&{items:?}), sorted"),
        result,
        expected,
    );
}

fn test_one_item() {
    check(&[5], &[&[5]]);
}

fn test_two_items() {
    check(&[1, 2], &[&[1, 2], &[2, 1]]);
}

fn test_three_items() {
    check(
        &[1, 2, 3],
        &[
            &[1, 2, 3],
            &[1, 3, 2],
            &[2, 1, 3],
            &[2, 3, 1],
            &[3, 1, 2],
            &[3, 2, 1],
        ],
    );
}

fn test_no_items() {
    check(&[], &[&[]]);
}

fn test_six_items() {
    let mut result = permutations(&[1, 2, 3, 4, 5, 6]);
    check_equal("the number of orders of 6 items", result.len(), 720);
    result.sort();
    result.dedup();
    check_equal("how many of them are different", result.len(), 720);
}

fn main() {
    run_tests![
        test_one_item,
        test_two_items,
        test_three_items,
        test_no_items,
        test_six_items,
    ];
}
