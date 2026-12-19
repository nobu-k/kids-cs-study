#[track_caller]
fn check(meetings: &[(u32, u32)], expected: usize) {
    check_equal(
        &format!("rooms_needed({meetings:?})"),
        rooms_needed(meetings),
        expected,
    );
}

fn test_the_example() {
    check(&[(8, 10), (9, 12), (11, 12), (11, 14)], 3);
}

fn test_no_meetings() {
    check(&[], 0);
}

fn test_one_after_the_other() {
    check(&[(8, 9), (9, 10), (10, 12)], 1);
}

fn test_any_order() {
    check(&[(11, 14), (8, 10), (11, 12), (9, 12)], 3);
}

fn test_a_long_meeting() {
    check(&[(8, 18), (9, 10), (10, 11), (11, 12)], 2);
}

fn test_the_busiest_moment_is_not_the_end() {
    check(&[(1, 5), (2, 5), (3, 5), (6, 7), (8, 9)], 3);
}

fn test_equal_meetings() {
    check(&[(8, 10), (8, 10), (8, 10)], 3);
}

fn test_thousands_of_meetings() {
    let starts = scrambled(80_000);
    let meetings: Vec<(u32, u32)> = starts
        .iter()
        .map(|&start| (start, start + 40_000))
        .collect();
    check_fast("rooms_needed with 80,000 meetings", || {
        check_equal(
            "the rooms for 80,000 meetings",
            rooms_needed(&meetings),
            40_000,
        );
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_no_meetings,
        test_one_after_the_other,
        test_any_order,
        test_a_long_meeting,
        test_the_busiest_moment_is_not_the_end,
        test_equal_meetings,
        test_thousands_of_meetings,
    ];
}
