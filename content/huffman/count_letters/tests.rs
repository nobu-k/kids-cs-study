#[track_caller]
fn check(text: &str, expected: &[(char, usize)]) {
    let expected: HashMap<char, usize> = expected.iter().copied().collect();
    check_equal(
        &format!("count_letters({text:?})"),
        count_letters(text),
        expected,
    );
}

fn test_the_example() {
    check(
        "abracadabra",
        &[('a', 5), ('b', 2), ('r', 2), ('c', 1), ('d', 1)],
    );
}

fn test_spaces_and_capital_letters() {
    check(
        "Oh no, no!",
        &[
            ('O', 1),
            ('h', 1),
            (' ', 2),
            ('n', 2),
            ('o', 2),
            (',', 1),
            ('!', 1),
        ],
    );
}

fn test_a_single_letter() {
    check("z", &[('z', 1)]);
}

fn test_an_empty_text() {
    check("", &[]);
}

fn main() {
    run_tests![
        test_the_example,
        test_spaces_and_capital_letters,
        test_a_single_letter,
        test_an_empty_text,
    ];
}
