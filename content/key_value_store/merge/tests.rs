#[track_caller]
fn check(
    newer: &[(&str, Option<&str>)],
    older: &[(&str, Option<&str>)],
    expected: Vec<(&str, Option<&str>)>,
) {
    let what = format!("merge(&{newer:?}, &{older:?})");
    check_equal(&what, merge(newer, older), expected);
}

fn test_the_example() {
    check(
        &[("bee", Some("7")), ("dog", None)],
        &[
            ("ant", Some("6")),
            ("bee", Some("6")),
            ("cow", Some("4")),
            ("dog", Some("4")),
        ],
        vec![
            ("ant", Some("6")),
            ("bee", Some("7")),
            ("cow", Some("4")),
            ("dog", None),
        ],
    );
}

fn test_different_keys() {
    check(
        &[("b", Some("1")), ("d", Some("1"))],
        &[("a", Some("2")), ("c", Some("2"))],
        vec![
            ("a", Some("2")),
            ("b", Some("1")),
            ("c", Some("2")),
            ("d", Some("1")),
        ],
    );
}

fn test_the_same_keys() {
    check(
        &[("a", Some("1")), ("b", Some("1"))],
        &[("a", Some("2")), ("b", Some("2"))],
        vec![("a", Some("1")), ("b", Some("1"))],
    );
}

fn test_one_table_is_empty() {
    check(&[("a", Some("1"))], &[], vec![("a", Some("1"))]);
    check(&[], &[("b", Some("2"))], vec![("b", Some("2"))]);
}

fn main() {
    run_tests![
        test_the_example,
        test_different_keys,
        test_the_same_keys,
        test_one_table_is_empty,
    ];
}
