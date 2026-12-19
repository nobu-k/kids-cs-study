#[track_caller]
fn check(pattern: &str, text: &str, expected: bool) {
    let result = matches_simple(pattern.as_bytes(), text.as_bytes());
    check_equal(
        &format!("matches_simple({pattern:?}, {text:?})"),
        result,
        expected,
    );
}

fn test_letters() {
    check("cat", "cat", true);
    check("cat", "cut", false);
}

fn test_dots() {
    check("c.t", "cut", true);
    check("...", "dog", true);
    check(".at", "cut", false);
}

fn test_different_lengths() {
    check("cat", "cats", false);
    check("cats", "cat", false);
    check("c.t", "cart", false);
}

fn test_empty() {
    check("", "", true);
    check("", "a", false);
    check(".", "", false);
}

fn main() {
    run_tests![test_letters, test_dots, test_different_lengths, test_empty];
}
