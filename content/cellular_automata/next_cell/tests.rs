#[track_caller]
fn check(rule: u8, expected: [u8; 8]) {
    let cells = [7, 6, 5, 4, 3, 2, 1, 0]
        .map(|case: u8| next_cell(rule, case >> 2 & 1, case >> 1 & 1, case & 1));
    let what = format!("the cells below 111, 110, 101, 100, 011, 010, 001, 000 for rule {rule}");
    check_equal(&what, cells, expected);
}

fn test_rule_30() {
    check(30, [0, 0, 0, 1, 1, 1, 1, 0]);
}

fn test_rule_90() {
    check(90, [0, 1, 0, 1, 1, 0, 1, 0]);
}

fn test_the_simplest_rules() {
    check(0, [0; 8]);
    check(255, [1; 8]);
}

fn main() {
    run_tests![test_rule_30, test_rule_90, test_the_simplest_rules];
}
