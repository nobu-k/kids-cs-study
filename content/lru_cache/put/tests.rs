#[track_caller]
fn check(capacity: usize, pairs: &[(&str, i64)], key: &str, value: i64, expected: &str) {
    let mut cache = cache_of(capacity, pairs);
    let before = describe(&cache);
    let what = format!("the list {before} with capacity {capacity} after put({key:?}, {value})");
    cache.put(key, value);
    check_equal(&what, describe(&cache).as_str(), expected);
    check_equal(
        &format!("{what}. The length"),
        cache.len(),
        expected.split_whitespace().count(),
    );
}

fn test_an_empty_cache() {
    check(3, &[], "A", 1, "A=1");
}

fn test_a_new_key() {
    check(3, &[("A", 1), ("C", 3)], "B", 2, "B=2 A=1 C=3");
}

fn test_a_new_key_in_a_full_cache() {
    check(3, &[("A", 1), ("C", 3), ("B", 2)], "D", 4, "D=4 A=1 C=3");
}

fn test_a_known_key() {
    check(3, &[("A", 1), ("C", 3), ("B", 2)], "C", 7, "C=7 A=1 B=2");
}

fn test_a_known_key_in_a_cache_with_one_entry() {
    check(1, &[("A", 1)], "A", 5, "A=5");
    check(1, &[("A", 1)], "B", 2, "B=2");
}

fn test_get_protects_an_entry() {
    let mut cache = Cache::new(2);
    cache.put("A", 1);
    cache.put("B", 2);
    cache.get("A");
    cache.put("C", 3);
    check_equal("A, which was used after B", cache.get("A"), Some(1));
    check_equal("B, which was used least recently", cache.get("B"), None);
}

fn test_many_entries() {
    let mut cache = Cache::new(10);
    for number in 0..1000 {
        cache.put(&(number % 37).to_string(), number);
    }
    let expected: Vec<String> = (990..1000)
        .rev()
        .map(|number| format!("{}={number}", number % 37))
        .collect();
    check_equal(
        "the list after 1000 calls of put",
        describe(&cache),
        expected.join(" "),
    );
}

fn main() {
    run_tests![
        test_an_empty_cache,
        test_a_new_key,
        test_a_new_key_in_a_full_cache,
        test_a_known_key,
        test_a_known_key_in_a_cache_with_one_entry,
        test_get_protects_an_entry,
        test_many_entries,
    ];
}
