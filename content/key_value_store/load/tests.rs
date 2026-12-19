#[track_caller]
fn check(lines: &[&str], expected: BTreeMap<&str, &str>) {
    let what = format!("load(&{lines:?})");
    check_equal(&what, load(lines), expected);
}

fn test_the_newest_line_counts() {
    check(
        &[
            "set color red",
            "set size 10",
            "set color blue",
            "delete size",
        ],
        BTreeMap::from([("color", "blue")]),
    );
}

fn test_a_key_comes_back() {
    check(
        &["set a 1", "delete a", "set a 2"],
        BTreeMap::from([("a", "2")]),
    );
}

fn test_deleted_but_never_set() {
    check(&["delete a", "set b 1"], BTreeMap::from([("b", "1")]));
}

fn test_an_empty_log() {
    check(&[], BTreeMap::from([]));
}

fn main() {
    run_tests![
        test_the_newest_line_counts,
        test_a_key_comes_back,
        test_deleted_but_never_set,
        test_an_empty_log,
    ];
}
