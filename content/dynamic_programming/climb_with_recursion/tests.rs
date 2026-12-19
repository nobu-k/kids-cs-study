#[track_caller]
fn check(steps: usize, expected: u64) {
    check_equal(
        &format!("climb_with_recursion({steps})"),
        climb_with_recursion(steps),
        expected,
    );
}

fn test_three_steps() {
    check(3, 3);
}

fn test_the_smallest_staircases() {
    check(0, 1);
    check(1, 1);
    check(2, 2);
}

fn test_more_steps() {
    check(5, 8);
    check(10, 89);
    check(20, 10946);
}

fn main() {
    run_tests![
        test_three_steps,
        test_the_smallest_staircases,
        test_more_steps,
    ];
}
