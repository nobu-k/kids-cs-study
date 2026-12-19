#[track_caller]
fn check(layers: &[BTreeMap<&str, Option<&str>>], path: &str, expected: Option<&str>) {
    let what = format!("read_file(&{layers:?}, {path:?})");
    check_equal(&what, read_file(layers, path), expected);
}

fn test_the_top_layer_hides_the_others() {
    check(
        &[
            BTreeMap::from([("app.conf", Some("debug"))]),
            BTreeMap::from([("app.py", Some("print()")), ("old.log", None)]),
            BTreeMap::from([("app.conf", Some("normal")), ("old.log", Some("hi"))]),
        ],
        "app.conf",
        Some("debug"),
    );
}

fn test_deleted_in_the_middle() {
    check(
        &[
            BTreeMap::from([("app.conf", Some("debug"))]),
            BTreeMap::from([("app.py", Some("print()")), ("old.log", None)]),
            BTreeMap::from([("app.conf", Some("normal")), ("old.log", Some("hi"))]),
        ],
        "old.log",
        None,
    );
}

fn test_in_the_middle() {
    check(
        &[
            BTreeMap::from([]),
            BTreeMap::from([("app.py", Some("print()"))]),
            BTreeMap::from([]),
        ],
        "app.py",
        Some("print()"),
    );
}

fn test_unknown() {
    check(&[BTreeMap::from([]), BTreeMap::from([])], "x", None);
}

fn main() {
    run_tests![
        test_the_top_layer_hides_the_others,
        test_deleted_in_the_middle,
        test_in_the_middle,
        test_unknown,
    ];
}
