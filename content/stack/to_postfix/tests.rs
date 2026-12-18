#[track_caller]
fn check(expression: &str, expected: &str) {
    let what = format!("{expression} in postfix notation");
    check_equal(&what, to_postfix(&words(expression)), words(expected));
}

fn test_one_number() {
    check("42", "42");
}

fn test_one_operator() {
    check("3 + 4", "3 4 +");
}

fn test_operators_with_the_same_precedence() {
    check("9 - 4 - 2", "9 4 - 2 -");
    check("9 - 4 + 2", "9 4 - 2 +");
}

fn test_operators_with_different_precedence() {
    check("3 + 4 * 2", "3 4 2 * +");
    check("3 * 4 + 2", "3 4 * 2 +");
    check("1 + 2 * 3 - 4", "1 2 3 * + 4 -");
}

fn test_brackets() {
    check("( 3 + 4 ) * 2", "3 4 + 2 *");
    check("9 - ( 4 - 2 )", "9 4 2 - -");
}

fn test_brackets_in_brackets() {
    check("2 * ( 3 + ( 4 - 1 ) * 5 )", "2 3 4 1 - 5 * + *");
}

fn main() {
    run_tests![
        test_one_number,
        test_one_operator,
        test_operators_with_the_same_precedence,
        test_operators_with_different_precedence,
        test_brackets,
        test_brackets_in_brackets,
    ];
}
