#[track_caller]
fn check(free: u32, programs: &[(u32, u32)], expected: bool) {
    let what = format!("is_safe({free:?}, &{programs:?})");
    check_equal(&what, is_safe(free, programs), expected);
}

fn test_the_example() {
    check(3, &[(5, 4), (2, 2), (2, 6)], true);
}

fn test_too_little_is_left() {
    check(1, &[(5, 4), (2, 2), (2, 6)], false);
}

fn test_one_can_finish_but_not_the_others() {
    check(2, &[(1, 2), (4, 9), (3, 8)], false);
}

fn test_nothing_more_is_needed() {
    check(0, &[(7, 0), (1, 5)], true);
}

fn test_no_programs() {
    check(0, &[], true);
}

fn main() {
    run_tests![
        test_the_example,
        test_too_little_is_left,
        test_one_can_finish_but_not_the_others,
        test_nothing_more_is_needed,
        test_no_programs,
    ];
}
