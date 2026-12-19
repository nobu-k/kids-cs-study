#[track_caller]
fn check(parents: &[usize], element: usize, expected_root: usize, expected_parents: &[usize]) {
    let what = format!("find_and_shorten of {element} in {parents:?}");
    let mut result = parents.to_vec();
    check_equal(&what, find_and_shorten(&mut result, element), expected_root);
    check_equal(
        &format!("the parents after {what}"),
        &result[..],
        expected_parents,
    );
}

fn test_the_example() {
    check(&[0, 1, 1, 2, 3], 4, 1, &[0, 1, 1, 1, 1]);
}

fn test_only_the_elements_on_the_way_change() {
    check(&[0, 0, 1, 2, 2, 4], 3, 0, &[0, 0, 0, 0, 2, 4]);
}

fn test_a_root() {
    check(&[0, 0, 1], 0, 0, &[0, 0, 1]);
}

fn test_a_child_of_the_root() {
    check(&[0, 0, 1], 1, 0, &[0, 0, 1]);
}

fn test_a_long_chain() {
    let mut parents: Vec<usize> = (0..5000_usize)
        .map(|element| element.saturating_sub(1))
        .collect();
    check_equal("the root", find_and_shorten(&mut parents, 4999), 0);
    check_equal(
        "every element points to the root",
        parents.iter().all(|&parent| parent == 0),
        true,
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_only_the_elements_on_the_way_change,
        test_a_root,
        test_a_child_of_the_root,
        test_a_long_chain,
    ];
}
