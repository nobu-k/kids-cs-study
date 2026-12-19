#[track_caller]
fn check(previous: &[usize], letter: char, word: &str, expected: &[usize]) {
    let what = format!("next_row(&{previous:?}, {letter:?}, {word:?})");
    let letters: Vec<char> = word.chars().collect();
    check_equal(
        &what,
        next_row(previous, letter, &letters),
        expected.to_vec(),
    );
}

fn test_the_first_letter() {
    check(&[0, 1, 2, 3, 4], 'p', "lane", &[1, 1, 2, 3, 4]);
}

fn test_equal_letters() {
    check(&[1, 1, 2, 3, 4], 'l', "lane", &[2, 1, 2, 3, 4]);
    check(&[2, 1, 2, 3, 4], 'a', "lane", &[3, 2, 1, 2, 3]);
}

fn test_the_last_letter() {
    check(&[3, 2, 1, 2, 3], 'n', "lane", &[4, 3, 2, 1, 2]);
}

fn test_the_same_word() {
    check(&[0, 1, 2], 'n', "no", &[1, 0, 1]);
    check(&[1, 0, 1], 'o', "no", &[2, 1, 0]);
}

fn test_an_empty_word() {
    check(&[0], 'x', "", &[1]);
}

fn main() {
    run_tests![
        test_the_first_letter,
        test_equal_letters,
        test_the_last_letter,
        test_the_same_word,
        test_an_empty_word,
    ];
}
