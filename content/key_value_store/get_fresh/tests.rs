#[track_caller]
fn check(entries: &BTreeMap<&str, (&str, u64)>, key: &str, now: u64, expected: Option<&str>) {
    let what = format!("get_fresh(&{entries:?}, {key:?}, {now:?})");
    check_equal(&what, get_fresh(entries, key, now), expected);
}

fn test_still_fresh() {
    check(
        &BTreeMap::from([("session:7", ("Ana", 1000)), ("weather", ("rain", 400))]),
        "session:7",
        500,
        Some("Ana"),
    );
}

fn test_expired() {
    check(
        &BTreeMap::from([("session:7", ("Ana", 1000)), ("weather", ("rain", 400))]),
        "weather",
        500,
        None,
    );
}

fn test_exactly_at_the_end() {
    check(&BTreeMap::from([("a", ("x", 10))]), "a", 10, None);
    check(&BTreeMap::from([("a", ("x", 10))]), "a", 9, Some("x"));
}

fn test_unknown() {
    check(&BTreeMap::from([("a", ("x", 10))]), "b", 1, None);
}

fn main() {
    run_tests![
        test_still_fresh,
        test_expired,
        test_exactly_at_the_end,
        test_unknown,
    ];
}
