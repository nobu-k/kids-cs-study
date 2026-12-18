fn test_insert_one_entry() {
    let mut m = HashMap::new();
    m.insert("cat", 7);
    check_equal("m.len()", m.len(), 1);
    check_equal("the entries", entries(&m), vec![("cat", 7)]);
    check_buckets(&m);
}

fn test_insert_several_entries() {
    let mut m = HashMap::new();
    m.insert("cat", 7);
    m.insert("ant", 5);
    m.insert("cow", 3);
    check_equal("m.len()", m.len(), 3);
    let expected = vec![("ant", 5), ("cat", 7), ("cow", 3)];
    check_equal("the entries", entries(&m), expected);
    check_buckets(&m);
}

fn test_insert_replaces_the_value() {
    let mut m = HashMap::new();
    m.insert("cat", 7);
    m.insert("ant", 5);
    m.insert("cat", 8);
    check_equal("m.len()", m.len(), 2);
    check_equal("the entries", entries(&m), vec![("ant", 5), ("cat", 8)]);
}

fn test_replacing_does_not_grow_the_map() {
    let mut m = map_of(&[("ant", 1), ("cat", 2), ("cow", 3), ("owl", 4)], 4);
    m.insert("owl", 5);
    check_equal("the number of buckets", m.buckets.len(), 4);
    check_equal("m.len()", m.len(), 4);
}

fn test_insert_when_there_are_as_many_entries_as_buckets() {
    let mut m = map_of(&[("ant", 1), ("cat", 2), ("cow", 3), ("owl", 4)], 4);
    m.insert("pig", 5);
    check_equal("the number of buckets", m.buckets.len(), 8);
    check_equal("m.len()", m.len(), 5);
    check_buckets(&m);
}

fn test_insert_many_entries() {
    let mut m = HashMap::new();
    for i in 0..100 {
        m.insert(&format!("key {i}"), i);
    }
    check_equal("m.len()", m.len(), 100);
    check_equal("the number of buckets", m.buckets.len(), 128);
    check_buckets(&m);
}

fn main() {
    run_tests![
        test_insert_one_entry,
        test_insert_several_entries,
        test_insert_replaces_the_value,
        test_replacing_does_not_grow_the_map,
        test_insert_when_there_are_as_many_entries_as_buckets,
        test_insert_many_entries,
    ];
}
