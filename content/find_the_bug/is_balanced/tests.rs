#[track_caller]
fn check(text: &str, expected: bool) {
    check_equal(
        &format!("is_balanced({text:?})"),
        is_balanced(text),
        expected,
    );
}

fn test_balanced_texts() {
    for text in ["", "(a + b)", "[(a), {b}]"] {
        check(text, true);
    }
}

fn test_the_wrong_partner() {
    check("(]", false);
    check("([)]", false);
}

fn test_a_closing_bracket_without_partner() {
    check(")", false);
    check("())", false);
}

fn test_an_opening_bracket_without_partner() {
    check("(", false);
    check("((a)", false);
}

fn main() {
    run_tests![
        test_balanced_texts,
        test_the_wrong_partner,
        test_a_closing_bracket_without_partner,
        test_an_opening_bracket_without_partner,
    ];
}
