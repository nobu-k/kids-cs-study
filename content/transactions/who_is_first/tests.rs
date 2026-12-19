#[track_caller]
fn check(steps: &[(u32, &str, &str)], expected: Vec<(u32, u32)>) {
    let what = format!("who_is_first(&{steps:?})");
    check_equal(&what, who_is_first(steps), expected);
}

fn test_in_both_directions() {
    check(
        &[
            (1, "read", "x"),
            (2, "write", "x"),
            (2, "read", "y"),
            (1, "write", "y"),
        ],
        vec![(1, 2), (2, 1)],
    );
}

fn test_one_after_the_other() {
    check(
        &[
            (1, "read", "x"),
            (1, "write", "x"),
            (2, "read", "x"),
            (2, "write", "x"),
        ],
        vec![(1, 2)],
    );
}

fn test_only_reading() {
    check(
        &[(1, "read", "x"), (2, "read", "x"), (3, "read", "x")],
        vec![],
    );
}

fn test_three_transactions() {
    check(
        &[
            (3, "write", "x"),
            (1, "read", "x"),
            (2, "write", "y"),
            (1, "write", "y"),
        ],
        vec![(2, 1), (3, 1)],
    );
}

fn main() {
    run_tests![
        test_in_both_directions,
        test_one_after_the_other,
        test_only_reading,
        test_three_transactions,
    ];
}
