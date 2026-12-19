#[track_caller]
fn check(used: &[bool], hand: usize, expected: (usize, Vec<bool>)) {
    let what = format!("choose_frame(&{used:?}, {hand:?})");
    check_equal(&what, choose_frame(used, hand), expected);
}

fn test_one_second_chance() {
    check(
        &[true, true, false, false],
        1,
        (2, vec![true, false, false, false]),
    );
}

fn test_not_used() {
    check(&[true, false, true], 1, (1, vec![true, false, true]));
}

fn test_around_the_end() {
    check(&[false, true, true], 1, (0, vec![false, false, false]));
}

fn test_all_are_used() {
    check(&[true, true, true], 2, (2, vec![false, false, false]));
}

fn main() {
    run_tests![
        test_one_second_chance,
        test_not_used,
        test_around_the_end,
        test_all_are_used,
    ];
}
