#[track_caller]
fn check(times: &[u32], expected: &[usize]) {
    check_equal(
        &format!("visits_in_last_hour({times:?})"),
        visits_in_last_hour(times),
        expected.to_vec(),
    );
}

fn test_the_example() {
    check(&[5, 20, 50, 64, 65, 130], &[1, 2, 3, 4, 4, 1]);
}

fn test_exactly_an_hour() {
    check(&[0, 59], &[1, 2]);
    check(&[0, 60], &[1, 1]);
}

fn test_visits_at_the_same_time() {
    check(&[10, 10, 10, 70], &[1, 2, 3, 1]);
}

fn test_no_visits() {
    check(&[], &[]);
}

fn test_long_pauses() {
    check(&[0, 100, 200, 300], &[1, 1, 1, 1]);
}

fn test_a_popular_museum() {
    let times: Vec<u32> = (0..120_000).map(|i| i / 2000).collect();
    check_fast("visits_in_last_hour with 120,000 visits", || {
        let last = visits_in_last_hour(&times).pop();
        check_equal("the last one of 120,000 visits", last, Some(120_000));
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_exactly_an_hour,
        test_visits_at_the_same_time,
        test_no_visits,
        test_long_pauses,
        test_a_popular_museum,
    ];
}
