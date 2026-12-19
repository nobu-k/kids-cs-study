#[track_caller]
fn check(key: &str, expected_value: Option<i64>, expected_list: &str) {
    let mut cache = cache_of(5, &[("C", 3), ("A", 1), ("B", 2)]);
    check_equal(
        &format!("get({key:?}) with the list C=3 A=1 B=2"),
        cache.get(key),
        expected_value,
    );
    check_equal(
        &format!("the list after get({key:?})"),
        describe(&cache).as_str(),
        expected_list,
    );
}

fn test_an_entry_in_the_middle() {
    check("A", Some(1), "A=1 C=3 B=2");
}

fn test_the_last_entry() {
    check("B", Some(2), "B=2 C=3 A=1");
}

fn test_the_first_entry() {
    check("C", Some(3), "C=3 A=1 B=2");
}

fn test_an_unknown_key() {
    check("X", None, "C=3 A=1 B=2");
}

fn test_an_empty_cache() {
    check_equal("get(\"A\") without entries", Cache::new(2).get("A"), None);
}

fn main() {
    run_tests![
        test_an_entry_in_the_middle,
        test_the_last_entry,
        test_the_first_entry,
        test_an_unknown_key,
        test_an_empty_cache,
    ];
}
