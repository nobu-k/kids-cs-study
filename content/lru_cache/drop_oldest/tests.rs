fn test_three_entries() {
    let mut cache = cache_of(3, &[("A", 1), ("C", 3), ("B", 2)]);
    let index = cache.indexes["B"];
    check_equal("the result of drop_oldest()", cache.drop_oldest(), index);
    check_equal(
        "the list A=1 C=3 B=2 after drop_oldest()",
        describe(&cache).as_str(),
        "A=1 C=3",
    );
}

fn test_the_hash_map_forgets_the_key() {
    let mut cache = cache_of(3, &[("A", 1), ("C", 3), ("B", 2)]);
    cache.drop_oldest();
    check_equal(
        "the hash map contains B",
        cache.indexes.contains_key("B"),
        false,
    );
    check_equal("the length", cache.len(), 2);
}

fn test_the_only_entry() {
    let mut cache = cache_of(1, &[("A", 1)]);
    cache.drop_oldest();
    check_equal(
        "the list A=1 after drop_oldest()",
        describe(&cache).as_str(),
        "",
    );
    check_equal("the length", cache.len(), 0);
}

fn main() {
    run_tests![
        test_three_entries,
        test_the_hash_map_forgets_the_key,
        test_the_only_entry,
    ];
}
