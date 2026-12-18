fn test_get_an_entry() {
    let m = map_of(&[("cat", 7)], 4);
    check_equal("m.get(\"cat\")", m.get("cat"), Some(&7));
}

fn test_get_entries_in_the_same_bucket() {
    let m = map_of(&[("cat", 7), ("ant", 5), ("cow", 3)], 1);
    check_equal("m.get(\"cat\")", m.get("cat"), Some(&7));
    check_equal("m.get(\"ant\")", m.get("ant"), Some(&5));
    check_equal("m.get(\"cow\")", m.get("cow"), Some(&3));
}

fn test_get_an_unknown_key() {
    let m = map_of(&[("cat", 7), ("ant", 5)], 1);
    check_equal("m.get(\"dog\")", m.get("dog"), None);
}

fn test_get_from_an_empty_map() {
    let m: HashMap<i32> = HashMap::new();
    check_equal("m.get(\"cat\")", m.get("cat"), None);
}

fn test_get_looks_only_into_one_bucket() {
    let mut m = map_of(&[("cat", 7)], 4);
    // Move the entry into a wrong bucket. Now it must not be found anymore.
    let right = m.bucket_index("cat");
    m.buckets.swap(right, (right + 1) % 4);
    let what = "m.get(\"cat\") when it is in a wrong bucket";
    check_equal(what, m.get("cat"), None);
}

fn test_get_from_many_entries() {
    let mut m = map_of(&[], 128);
    for i in 0..100 {
        let key = format!("key {i}");
        let index = m.bucket_index(&key);
        m.buckets[index].push(Entry { key, value: i });
    }
    for i in 0..100 {
        let key = format!("key {i}");
        check_equal(&format!("m.get({key:?})"), m.get(&key), Some(&i));
    }
}

fn main() {
    run_tests![
        test_get_an_entry,
        test_get_entries_in_the_same_bucket,
        test_get_an_unknown_key,
        test_get_from_an_empty_map,
        test_get_looks_only_into_one_bucket,
        test_get_from_many_entries,
    ];
}
