#[track_caller]
fn check(versions: &[(u64, i64)], snapshot: u64, expected: Option<i64>) {
    let what = format!("visible(&{versions:?}, {snapshot:?})");
    check_equal(&what, visible(versions, snapshot), expected);
}

fn test_between_two_versions() {
    check(&[(10, 100), (20, 80), (30, 50)], 25, Some(80));
}

fn test_exactly_at_the_time() {
    check(&[(10, 100), (20, 80), (30, 50)], 20, Some(80));
}

fn test_the_newest_one() {
    check(&[(10, 100), (20, 80), (30, 50)], 99, Some(50));
}

fn test_it_did_not_exist_yet() {
    check(&[(10, 100)], 5, None);
}

fn test_no_versions() {
    check(&[], 5, None);
}

fn main() {
    run_tests![
        test_between_two_versions,
        test_exactly_at_the_time,
        test_the_newest_one,
        test_it_did_not_exist_yet,
        test_no_versions,
    ];
}
