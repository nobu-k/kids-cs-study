#[track_caller]
fn check(address: &str, expected: &str) {
    let table = [("10.7.", "Hamburg"), ("", "Paris"), ("10.", "Berlin")];
    let what = format!("next_hop(&{table:?}, {address:?})");
    check_equal(&what, next_hop(&table, address), expected);
}

fn test_the_longest_one_wins() {
    check("10.7.0.5", "Hamburg");
}

fn test_a_shorter_one() {
    check("10.9.1.1", "Berlin");
    check("10.70.1.1", "Berlin");
}

fn test_everything_else() {
    check("99.1.2.3", "Paris");
}

fn main() {
    run_tests![
        test_the_longest_one_wins,
        test_a_shorter_one,
        test_everything_else,
    ];
}
