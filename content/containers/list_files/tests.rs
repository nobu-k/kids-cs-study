#[track_caller]
fn check(layers: &[BTreeMap<&str, Option<&str>>], expected: Vec<&str>) {
    let what = format!("list_files(&{layers:?})");
    check_equal(&what, list_files(layers), expected);
}

fn test_the_example() {
    check(
        &[
            BTreeMap::from([("b", Some("2")), ("d", Some("1"))]),
            BTreeMap::from([("b", None)]),
            BTreeMap::from([("a", Some("1")), ("b", Some("1")), ("c", Some("1"))]),
        ],
        vec!["a", "b", "c", "d"],
    );
}

fn test_everything_is_deleted() {
    check(
        &[
            BTreeMap::from([("a", None)]),
            BTreeMap::from([("a", Some("1"))]),
        ],
        vec![],
    );
}

fn test_deleted_but_never_there() {
    check(
        &[
            BTreeMap::from([("x", None)]),
            BTreeMap::from([("a", Some("1"))]),
        ],
        vec!["a"],
    );
}

fn test_no_layers() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_the_example,
        test_everything_is_deleted,
        test_deleted_but_never_there,
        test_no_layers,
    ];
}
