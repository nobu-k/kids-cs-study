#[track_caller]
fn check(versions: &[(u64, i64)], oldest: u64, expected: Vec<(u64, i64)>) {
    let what = format!("vacuum(&{versions:?}, {oldest:?})");
    check_equal(&what, vacuum(versions, oldest), expected);
}

fn test_two_can_go() {
    check(
        &[(10, 100), (20, 80), (30, 50), (40, 70)],
        35,
        vec![(30, 50), (40, 70)],
    );
}

fn test_exactly_at_the_time() {
    check(
        &[(10, 100), (20, 80), (30, 50)],
        20,
        vec![(20, 80), (30, 50)],
    );
}

fn test_everybody_sees_the_newest() {
    check(&[(10, 100), (20, 80)], 99, vec![(20, 80)]);
}

fn test_all_are_still_necessary() {
    check(&[(10, 100), (20, 80)], 5, vec![(10, 100), (20, 80)]);
}

fn test_no_versions() {
    check(&[], 5, vec![]);
}

fn main() {
    run_tests![
        test_two_can_go,
        test_exactly_at_the_time,
        test_everybody_sees_the_newest,
        test_all_are_still_necessary,
        test_no_versions,
    ];
}
