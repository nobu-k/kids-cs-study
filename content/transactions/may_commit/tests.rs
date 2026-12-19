#[track_caller]
fn check(began: u64, writes: &[&str], commits: &[(u64, &str)], expected: bool) {
    let what = format!("may_commit({began:?}, &{writes:?}, &{commits:?})");
    check_equal(&what, may_commit(began, writes, commits), expected);
}

fn test_somebody_was_faster() {
    check(10, &["seat 12"], &[(15, "seat 12")], false);
}

fn test_another_item() {
    check(10, &["seat 12"], &[(15, "seat 13")], true);
}

fn test_before_the_beginning() {
    check(10, &["seat 12"], &[(4, "seat 12"), (10, "seat 12")], true);
}

fn test_one_of_several_items() {
    check(10, &["a", "b", "c"], &[(11, "x"), (12, "c")], false);
}

fn test_only_reading() {
    check(10, &[], &[(11, "x")], true);
}

fn main() {
    run_tests![
        test_somebody_was_faster,
        test_another_item,
        test_before_the_beginning,
        test_one_of_several_items,
        test_only_reading,
    ];
}
