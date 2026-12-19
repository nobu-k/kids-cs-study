#[track_caller]
fn check(text: &str, expected: &[&str]) {
    let words: Vec<String> = split_words(text).into();
    let expected: Vec<String> = expected.iter().map(|word| word.to_string()).collect();
    check_equal(&format!("split_words({text:?})"), words, expected);
}

fn test_the_example() {
    check("2 * (3 + 4)", &["2", "*", "(", "3", "+", "4", ")"]);
}

fn test_numbers_with_several_digits() {
    check("12 + 345", &["12", "+", "345"]);
}

fn test_numbers_with_a_point() {
    check("3.5 - 0.25", &["3.5", "-", "0.25"]);
}

fn test_without_spaces() {
    check("2*(30-x)", &["2", "*", "(", "30", "-", "x", ")"]);
}

fn test_names() {
    check("price * two", &["price", "*", "two"]);
    check("3x", &["3", "x"]);
}

fn test_many_spaces() {
    check("  1   +  2 ", &["1", "+", "2"]);
}

fn test_an_empty_text() {
    check("", &[]);
}

fn main() {
    run_tests![
        test_the_example,
        test_numbers_with_several_digits,
        test_numbers_with_a_point,
        test_without_spaces,
        test_names,
        test_many_spaces,
        test_an_empty_text,
    ];
}
