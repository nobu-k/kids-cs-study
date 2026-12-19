#[track_caller]
fn check(words: &str, expected: &[&str]) {
    let words: Vec<&str> = words.split_whitespace().collect();
    let expected: Vec<Vec<&str>> = expected
        .iter()
        .map(|group| group.split_whitespace().collect())
        .collect();
    check_equal(
        &format!("same_letters({words:?})"),
        same_letters(&words),
        expected,
    );
}

fn test_the_example() {
    check(
        "listen act silent dog cat enlist",
        &["listen silent enlist", "act cat", "dog"],
    );
}

fn test_no_words() {
    check("", &[]);
}

fn test_all_words_are_different() {
    check("one two three", &["one", "two", "three"]);
}

fn test_the_same_word_twice() {
    check("tea eat tea", &["tea eat tea"]);
}

fn test_repeated_letters_count() {
    check("aab abb bab aba", &["aab aba", "abb bab"]);
}

fn test_thousands_of_words() {
    let letters: Vec<char> = "abcdefghij".chars().collect();
    let to_word = |number: u32| {
        let digits = number.to_string();
        digits
            .bytes()
            .map(|digit| letters[usize::from(digit - b'0')])
            .collect()
    };
    let words: Vec<String> = scrambled(40_000).into_iter().map(to_word).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    check_fast("same_letters with 40,000 words", || {
        let count = same_letters(&words).len();
        check_equal("the number of groups of 40,000 words", count, 2537);
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_no_words,
        test_all_words_are_different,
        test_the_same_word_twice,
        test_repeated_letters_count,
        test_thousands_of_words,
    ];
}
