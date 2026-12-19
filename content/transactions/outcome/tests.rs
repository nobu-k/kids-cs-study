#[track_caller]
fn check(answers: &[Option<&str>], expected: &str) {
    let what = format!("outcome(&{answers:?})");
    check_equal(&what, outcome(answers), expected);
}

fn test_everybody_agrees() {
    check(&[Some("yes"), Some("yes"), Some("yes")], "commit");
}

fn test_one_says_no() {
    check(&[Some("yes"), Some("no"), Some("yes")], "abort");
}

fn test_one_does_not_answer() {
    check(&[Some("yes"), Some("yes"), None], "abort");
}

fn test_nobody_answers() {
    check(&[None, None], "abort");
}

fn main() {
    run_tests![
        test_everybody_agrees,
        test_one_says_no,
        test_one_does_not_answer,
        test_nobody_answers,
    ];
}
