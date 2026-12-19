#[track_caller]
fn check(votes: &[&str], computers: usize, expected: Option<&str>) {
    let what = format!("majority(&{votes:?}, {computers})");
    check_equal(&what, majority(votes, computers), expected);
}

fn test_everybody_votes() {
    check(&["blue", "red", "blue", "blue", "red"], 5, Some("blue"));
}

fn test_some_votes_are_missing() {
    check(&["blue", "blue", "blue"], 5, Some("blue"));
    check(&["red", "red"], 5, None);
}

fn test_exactly_half_is_not_enough() {
    check(&["red", "red", "blue", "blue"], 4, None);
}

fn test_no_votes() {
    check(&[], 3, None);
}

fn main() {
    run_tests![
        test_everybody_votes,
        test_some_votes_are_missing,
        test_exactly_half_is_not_enough,
        test_no_votes,
    ];
}
