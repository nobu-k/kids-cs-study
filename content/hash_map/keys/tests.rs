#[track_caller]
fn check_keys(map: &HashMap<i32>, expected: &[&str]) {
    let mut keys = map.keys();
    keys.sort();
    check_equal("the keys (sorted by the test)", keys, expected.to_vec());
}

fn test_keys_in_different_buckets() {
    let m = map_of(&[("cat", 7), ("ant", 5), ("dog", 1)], 4);
    check_keys(&m, &["ant", "cat", "dog"]);
}

fn test_keys_in_the_same_bucket() {
    let m = map_of(&[("cat", 7), ("ant", 5)], 1);
    check_keys(&m, &["ant", "cat"]);
}

fn test_keys_of_an_empty_map() {
    check_keys(&HashMap::new(), &[]);
}

fn test_keys_when_most_buckets_are_empty() {
    let m = map_of(&[("cat", 7), ("ant", 5)], 64);
    check_keys(&m, &["ant", "cat"]);
}

fn main() {
    run_tests![
        test_keys_in_different_buckets,
        test_keys_in_the_same_bucket,
        test_keys_of_an_empty_map,
        test_keys_when_most_buckets_are_empty,
    ];
}
