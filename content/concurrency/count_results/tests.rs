fn test_only_two_results_are_possible() {
    let results: Vec<i32> = count_results().into_keys().collect();
    check_equal("the results", results, vec![1, 2]);
}

fn test_how_often() {
    // Only if one thread does everything before the other one begins, the result is right.
    let expected = BTreeMap::from([(1, 18), (2, 2)]);
    check_equal("count_results()", count_results(), expected);
}

fn main() {
    run_tests![test_only_two_results_are_possible, test_how_often];
}
