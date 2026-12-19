#[track_caller]
fn check(accepting: &[&str], text: &str, expected: bool) {
    let table = Table::from([
        (("even", '0'), "even"),
        (("even", '1'), "odd"),
        (("odd", '0'), "odd"),
        (("odd", '1'), "even"),
    ]);
    let what = format!("accepts(&even_ones, \"even\", &{accepting:?}, {text:?})");
    check_equal(&what, accepts(&table, "even", accepting, text), expected);
}

fn test_even() {
    check(&["even"], "1001", true);
    check(&["even"], "0", true);
}

fn test_odd() {
    check(&["even"], "10110", false);
    check(&["even"], "1", false);
}

fn test_an_empty_text() {
    check(&["even"], "", true);
}

fn test_other_accepting_states() {
    check(&["odd"], "1", true);
    check(&["odd", "even"], "1", true);
    check(&[], "1", false);
}

fn main() {
    run_tests![
        test_even,
        test_odd,
        test_an_empty_text,
        test_other_accepting_states,
    ];
}
