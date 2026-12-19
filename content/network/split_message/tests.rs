#[track_caller]
fn check(text: &str, size: usize, expected: &[(usize, &str)]) {
    let expected = expected
        .iter()
        .map(|&(number, part)| (number, part.to_owned()));
    let what = format!("split_message({text:?}, {size})");
    check_equal(&what, split_message(text, size), expected.collect());
}

fn test_the_example() {
    check(
        "Hello, world!",
        5,
        &[(0, "Hello"), (1, ", wor"), (2, "ld!")],
    );
}

fn test_it_fits_exactly() {
    check("abcdef", 3, &[(0, "abc"), (1, "def")]);
}

fn test_a_short_message() {
    check("Hi", 100, &[(0, "Hi")]);
    check("", 100, &[]);
}

fn main() {
    run_tests![test_the_example, test_it_fits_exactly, test_a_short_message];
}
