#[track_caller]
fn check(text: &str, expected: bool) {
    let what = format!("brackets_match({text:?})");
    check_equal(&what, brackets_match(text), expected);
}

fn test_matching_brackets() {
    check("()", true);
    check("([]{})", true);
    check("f(a[1], {2})", true);
}

fn test_wrong_closing_bracket() {
    check("(]", false);
    check("f(a[1)]", false);
}

fn test_bracket_that_is_never_closed() {
    check("(", false);
    check("f(a[1]", false);
}

fn test_bracket_that_was_never_opened() {
    check(")", false);
    check("f(a))", false);
    check(")(", false);
}

fn test_text_without_brackets() {
    check("", true);
    check("a + b", true);
}

fn main() {
    run_tests![
        test_matching_brackets,
        test_wrong_closing_bracket,
        test_bracket_that_is_never_closed,
        test_bracket_that_was_never_opened,
        test_text_without_brackets,
    ];
}
