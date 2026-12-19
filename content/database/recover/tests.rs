use Entry::{Commit, Set};

#[track_caller]
fn check(log: &[Entry], expected: &[(&'static str, i32)]) {
    let what = format!("recover(&{log:?})");
    check_equal(&what, recover(log), expected.iter().copied().collect());
}

fn test_the_example() {
    let log = [
        Set(1, "Ana", 50),
        Set(2, "Cem", 7),
        Set(1, "Ben", 70),
        Commit(1),
        Set(2, "Ana", 0),
    ];
    check(&log, &[("Ana", 50), ("Ben", 70)]);
}

fn test_the_last_change_wins() {
    let log = [Set(1, "Ana", 50), Commit(1), Set(2, "Ana", 60), Commit(2)];
    check(&log, &[("Ana", 60)]);
}

fn test_nothing_is_complete() {
    check(&[Set(1, "Ana", 50), Set(1, "Ben", 70)], &[]);
}

fn test_an_empty_log() {
    check(&[], &[]);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_last_change_wins,
        test_nothing_is_complete,
        test_an_empty_log,
    ];
}
