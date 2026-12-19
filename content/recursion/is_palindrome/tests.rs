#[track_caller]
fn check(text: &str, expected: bool) {
    let letters: Vec<char> = text.chars().collect();
    check_equal(
        &format!("is_palindrome({text:?})"),
        is_palindrome(&letters),
        expected,
    );
}

fn test_odd_length() {
    check("level", true);
}

fn test_even_length() {
    check("noon", true);
}

fn test_different_ends() {
    check("stack", false);
}

fn test_difference_inside() {
    check("abcdba", false);
    check("abca", false);
}

fn test_one_letter() {
    check("a", true);
}

fn test_no_letters() {
    check("", true);
}

fn test_two_letters() {
    check("aa", true);
    check("ab", false);
}

fn main() {
    run_tests![
        test_odd_length,
        test_even_length,
        test_different_ends,
        test_difference_inside,
        test_one_letter,
        test_no_letters,
        test_two_letters,
    ];
}
