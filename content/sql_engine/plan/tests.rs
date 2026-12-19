#[track_caller]
fn check(clauses: &BTreeMap<&str, Vec<&str>>, expected: Vec<&str>) {
    let what = format!("plan(&{clauses:?})");
    check_equal(&what, plan(clauses), expected);
}

fn test_a_short_query() {
    check(
        &BTreeMap::from([("SELECT", vec!["title"]), ("FROM", vec!["book"])]),
        vec!["FROM", "SELECT"],
    );
}

fn test_a_condition_and_a_limit() {
    check(
        &BTreeMap::from([
            ("SELECT", vec!["title"]),
            ("FROM", vec!["book"]),
            ("WHERE", vec!["year", ">", "1900"]),
            ("LIMIT", vec!["3"]),
        ]),
        vec!["FROM", "WHERE", "LIMIT", "SELECT"],
    );
}

fn test_groups() {
    check(
        &BTreeMap::from([
            ("SELECT", vec!["name", "count"]),
            ("FROM", vec!["book"]),
            ("JOIN", vec!["author", "ON", "author_id", "=", "id"]),
            ("GROUP", vec!["name"]),
            ("ORDER", vec!["count", "DESC"]),
        ]),
        vec!["FROM", "JOIN", "GROUP", "ORDER", "SELECT"],
    );
}

fn main() {
    run_tests![
        test_a_short_query,
        test_a_condition_and_a_limit,
        test_groups,
    ];
}
