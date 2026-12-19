#[track_caller]
fn check(pairs: &[(&str, i64)], key: &str, expected: &str) {
    let mut cache = cache_of(5, pairs);
    let before = describe(&cache);
    cache.unlink(cache.indexes[key]);
    check_equal(
        &format!("the list {before} after taking out {key}"),
        describe(&cache).as_str(),
        expected,
    );
}

fn test_an_entry_in_the_middle() {
    check(&[("C", 3), ("A", 1), ("B", 2)], "A", "C=3 B=2");
}

fn test_the_first_entry() {
    check(&[("C", 3), ("A", 1), ("B", 2)], "C", "A=1 B=2");
}

fn test_the_last_entry() {
    check(&[("C", 3), ("A", 1), ("B", 2)], "B", "C=3 A=1");
}

fn test_the_only_entry() {
    check(&[("A", 1)], "A", "");
}

fn main() {
    run_tests![
        test_an_entry_in_the_middle,
        test_the_first_entry,
        test_the_last_entry,
        test_the_only_entry,
    ];
}
