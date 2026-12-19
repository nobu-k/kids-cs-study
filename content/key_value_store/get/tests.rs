#[track_caller]
fn check(tables: &[BTreeMap<&str, Option<&str>>], key: &str, expected: Option<&str>) {
    let what = format!("get(&{tables:?}, {key:?})");
    check_equal(&what, get(tables, key), expected);
}

fn test_the_newest_value() {
    check(
        &[
            BTreeMap::from([("color", Some("blue"))]),
            BTreeMap::from([("size", None)]),
            BTreeMap::from([("color", Some("red")), ("size", Some("10"))]),
        ],
        "color",
        Some("blue"),
    );
}

fn test_a_tombstone() {
    check(
        &[
            BTreeMap::from([("color", Some("blue"))]),
            BTreeMap::from([("size", None)]),
            BTreeMap::from([("color", Some("red")), ("size", Some("10"))]),
        ],
        "size",
        None,
    );
}

fn test_only_in_the_oldest_table() {
    check(
        &[
            BTreeMap::from([("a", Some("1"))]),
            BTreeMap::from([("b", Some("2"))]),
            BTreeMap::from([("c", Some("3"))]),
        ],
        "c",
        Some("3"),
    );
}

fn test_unknown() {
    check(&[BTreeMap::from([("a", Some("1"))])], "x", None);
}

fn test_created_again_after_deleting() {
    check(
        &[
            BTreeMap::from([("a", Some("2"))]),
            BTreeMap::from([("a", None)]),
            BTreeMap::from([("a", Some("1"))]),
        ],
        "a",
        Some("2"),
    );
}

fn main() {
    run_tests![
        test_the_newest_value,
        test_a_tombstone,
        test_only_in_the_oldest_table,
        test_unknown,
        test_created_again_after_deleting,
    ];
}
