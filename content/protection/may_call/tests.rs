#[track_caller]
fn check(rules: &[(bool, &str)], call: &str, expected: bool) {
    let what = format!("may_call(&{rules:?}, {call:?})");
    check_equal(&what, may_call(rules, call), expected);
}

fn test_allowed_and_denied() {
    check(
        &[(true, "read"), (false, "write"), (false, "*")],
        "read",
        true,
    );
    check(
        &[(true, "read"), (false, "write"), (false, "*")],
        "write",
        false,
    );
}

fn test_everything_else() {
    check(&[(false, "write"), (true, "*")], "time", true);
    check(&[(false, "write"), (true, "*")], "write", false);
}

fn test_the_first_rule_wins() {
    check(&[(true, "*"), (false, "write")], "write", true);
}

fn test_no_rule_fits() {
    check(&[(true, "read")], "connect", false);
    check(&[], "read", false);
}

fn main() {
    run_tests![
        test_allowed_and_denied,
        test_everything_else,
        test_the_first_rule_wins,
        test_no_rule_fits,
    ];
}
