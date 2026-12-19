#[track_caller]
fn check(tokens: &[&str], expected: BTreeMap<&str, Vec<&str>>) {
    let what = format!("split_clauses(&{tokens:?})");
    check_equal(&what, split_clauses(tokens), expected);
}

fn test_two_clauses() {
    check(
        &["SELECT", "title", "FROM", "book"],
        BTreeMap::from([("SELECT", vec!["title"]), ("FROM", vec!["book"])]),
    );
}

fn test_several_columns() {
    check(
        &[
            "SELECT", "title", ",", "year", "FROM", "book", "ORDER", "BY", "year", "DESC",
        ],
        BTreeMap::from([
            ("SELECT", vec!["title", "year"]),
            ("FROM", vec!["book"]),
            ("ORDER", vec!["year", "DESC"]),
        ]),
    );
}

fn test_a_condition() {
    check(
        &[
            "SELECT", "title", "FROM", "book", "WHERE", "year", "=", "1815", "LIMIT", "3",
        ],
        BTreeMap::from([
            ("SELECT", vec!["title"]),
            ("FROM", vec!["book"]),
            ("WHERE", vec!["year", "=", "1815"]),
            ("LIMIT", vec!["3"]),
        ]),
    );
}

fn main() {
    run_tests![test_two_clauses, test_several_columns, test_a_condition,];
}
