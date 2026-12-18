fn test_grow_doubles_the_number_of_buckets() {
    let mut m: HashMap<i32> = HashMap::new();
    m.grow();
    check_equal("the number of buckets", m.buckets.len(), 8);
    m.grow();
    check_equal("the number of buckets", m.buckets.len(), 16);
}

fn test_grow_keeps_the_entries() {
    let mut m = map_of(&[("ant", 5), ("cat", 7), ("cow", 3)], 4);
    m.grow();
    check_equal("the number of buckets", m.buckets.len(), 8);
    check_equal("m.len()", m.len(), 3);
    let expected = vec![("ant", 5), ("cat", 7), ("cow", 3)];
    check_equal("the entries", entries(&m), expected);
}

fn test_grow_moves_the_entries_to_their_new_buckets() {
    let mut m = map_of(&[("ant", 5), ("cat", 7), ("cow", 3), ("owl", 1)], 4);
    m.grow();
    check_equal("the number of buckets", m.buckets.len(), 8);
    check_buckets(&m);
}

fn test_grow_with_many_entries() {
    let keys: Vec<String> = (0..100).map(|i| format!("key {i}")).collect();
    let pairs: Vec<(&str, i32)> = keys.iter().map(|key| (key.as_str(), 1)).collect();
    let mut m = map_of(&pairs, 4);
    for _ in 0..5 {
        m.grow();
    }
    check_equal("the number of buckets", m.buckets.len(), 128);
    check_equal("the number of entries", entries(&m).len(), 100);
    check_buckets(&m);
}

fn main() {
    run_tests![
        test_grow_doubles_the_number_of_buckets,
        test_grow_keeps_the_entries,
        test_grow_moves_the_entries_to_their_new_buckets,
        test_grow_with_many_entries,
    ];
}
