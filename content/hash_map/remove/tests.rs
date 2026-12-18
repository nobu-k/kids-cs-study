fn test_remove_an_entry() {
    let mut m = map_of(&[("cat", 7), ("ant", 5), ("cow", 3)], 4);
    check_equal("m.remove(\"ant\")", m.remove("ant"), Some(5));
    check_equal("m.len()", m.len(), 2);
    check_equal("the entries", entries(&m), vec![("cat", 7), ("cow", 3)]);
}

fn test_remove_entries_from_the_same_bucket() {
    let mut m = map_of(&[("cat", 7), ("ant", 5), ("dog", 1)], 1);
    check_equal("m.remove(\"ant\")", m.remove("ant"), Some(5));
    check_equal("the entries", entries(&m), vec![("cat", 7), ("dog", 1)]);
    check_equal("m.remove(\"dog\")", m.remove("dog"), Some(1));
    check_equal("the entries", entries(&m), vec![("cat", 7)]);
    check_equal("m.remove(\"cat\")", m.remove("cat"), Some(7));
    check_equal("the entries", entries(&m), vec![]);
}

fn test_remove_an_unknown_key() {
    let mut m = map_of(&[("cat", 7), ("ant", 5)], 1);
    check_equal("m.remove(\"dog\")", m.remove("dog"), None);
    check_equal("m.len()", m.len(), 2);
    check_equal("the entries", entries(&m), vec![("ant", 5), ("cat", 7)]);
}

fn test_remove_a_key_twice() {
    let mut m = map_of(&[("cat", 7)], 4);
    check_equal("the first m.remove(\"cat\")", m.remove("cat"), Some(7));
    check_equal("the second m.remove(\"cat\")", m.remove("cat"), None);
    check_equal("m.len()", m.len(), 0);
}

fn main() {
    run_tests![
        test_remove_an_entry,
        test_remove_entries_from_the_same_bucket,
        test_remove_an_unknown_key,
        test_remove_a_key_twice,
    ];
}
