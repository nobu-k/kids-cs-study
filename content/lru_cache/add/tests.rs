#[track_caller]
fn check(capacity: usize, pairs: &[(&str, i64)], key: &str, value: i64, expected: &str) {
    let mut cache = cache_of(capacity, pairs);
    let before = describe(&cache);
    let what = format!("the list {before} with capacity {capacity} after add({key:?}, {value})");
    cache.add(key, value);
    check_equal(&what, describe(&cache).as_str(), expected);
    let length = expected.split_whitespace().count();
    check_equal(&format!("{what}. The length"), cache.len(), length);
}

fn test_an_empty_cache() {
    check(3, &[], "A", 1, "A=1");
}

fn test_there_is_room() {
    check(3, &[("A", 1), ("C", 3)], "B", 2, "B=2 A=1 C=3");
}

fn test_the_cache_is_full() {
    let pairs = [("A", 1), ("C", 3), ("B", 2)];
    check(3, &pairs, "D", 4, "D=4 A=1 C=3");
}

fn test_a_cache_with_room_for_one_entry() {
    check(1, &[("A", 1)], "B", 2, "B=2");
}

fn test_the_place_of_the_dropped_entry_is_used_again() {
    let mut cache = Cache::new(2);
    for key in ["A", "B", "C", "D", "E"] {
        cache.add(key, 1);
    }
    let what = "the length of entries for capacity 2, with the special one";
    check_equal(what, cache.entries.len(), 3);
}

fn main() {
    run_tests![
        test_an_empty_cache,
        test_there_is_room,
        test_the_cache_is_full,
        test_a_cache_with_room_for_one_entry,
        test_the_place_of_the_dropped_entry_is_used_again,
    ];
}
