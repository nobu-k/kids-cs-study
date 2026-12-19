fn add(cache: &mut Cache, key: &str, value: i64) {
    let index = cache.entries.len();
    let key = key.to_string();
    cache.indexes.insert(key.clone(), index);
    // The links are wrong until link_first has set them.
    cache.entries.push(Entry {
        key,
        value,
        previous: 99,
        next: 99,
    });
    cache.link_first(index);
}

fn test_an_empty_list() {
    let mut cache = Cache::new(5);
    add(&mut cache, "A", 1);
    check_equal(
        "the list after adding A=1",
        describe(&cache).as_str(),
        "A=1",
    );
}

fn test_other_entries() {
    let mut cache = cache_of(5, &[("C", 3), ("A", 1)]);
    add(&mut cache, "B", 2);
    check_equal(
        "the list C=3 A=1 after adding B=2",
        describe(&cache).as_str(),
        "B=2 C=3 A=1",
    );
}

fn test_several_entries() {
    let mut cache = Cache::new(5);
    for (key, value) in [("A", 1), ("B", 2), ("C", 3)] {
        add(&mut cache, key, value);
    }
    check_equal(
        "the list after adding A=1, B=2 and C=3",
        describe(&cache).as_str(),
        "C=3 B=2 A=1",
    );
}

fn test_moving_an_entry() {
    let mut cache = cache_of(5, &[("C", 3), ("A", 1), ("B", 2)]);
    let index = cache.indexes["B"];
    cache.unlink(index);
    cache.link_first(index);
    check_equal(
        "the list C=3 A=1 B=2 after moving B",
        describe(&cache).as_str(),
        "B=2 C=3 A=1",
    );
}

fn main() {
    run_tests![
        test_an_empty_list,
        test_other_entries,
        test_several_entries,
        test_moving_an_entry,
    ];
}
