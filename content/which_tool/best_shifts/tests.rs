#[track_caller]
fn check(payments: &[u64], expected: u64) {
    check_equal(
        &format!("best_shifts({payments:?})"),
        best_shifts(payments),
        expected,
    );
}

fn test_the_example() {
    check(&[20, 50, 40, 10, 60], 120);
}

fn test_one_day() {
    check(&[70], 70);
}

fn test_no_days() {
    check(&[], 0);
}

fn test_two_days() {
    check(&[30, 80], 80);
}

fn test_every_second_day_is_not_the_best() {
    check(&[60, 10, 20, 70], 130);
}

fn test_the_best_day_is_not_in_the_best_plan() {
    check(&[50, 60, 50], 100);
}

fn test_several_days_off() {
    check(&[90, 10, 10, 10, 90, 20], 190);
}

fn test_many_days() {
    let payments: Vec<u64> = (0..45).map(|day| 10 + day * 7 % 13).collect();
    check_fast("best_shifts with 45 days", || check(&payments, 405));
}

fn main() {
    run_tests![
        test_the_example,
        test_one_day,
        test_no_days,
        test_two_days,
        test_every_second_day_is_not_the_best,
        test_the_best_day_is_not_in_the_best_plan,
        test_several_days_off,
        test_many_days,
    ];
}
