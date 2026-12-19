const WORDS: [&str; 9] = [
    "in", "plan", "plane", "planet", "plant", "tan", "tea", "ten", "to",
];

#[track_caller]
fn check(word: &str, words: &[&str], limit: usize, expected: &[(usize, &str)]) {
    let what = format!("similar_words({word:?}, trie of {words:?}, {limit})");
    let expected: Vec<(usize, String)> = expected
        .iter()
        .map(|(distance, word)| (*distance, word.to_string()))
        .collect();
    check_equal(
        &what,
        similar_words(word, &make_trie(words), limit),
        expected,
    );
}

fn test_the_word_itself() {
    check("ten", &WORDS, 0, &[(0, "ten")]);
}

fn test_one_change() {
    check("tan", &WORDS, 1, &[(0, "tan"), (1, "ten")]);
    check(
        "plann",
        &WORDS,
        1,
        &[(1, "plan"), (1, "plane"), (1, "plant")],
    );
}

fn test_two_changes() {
    check(
        "plann",
        &WORDS,
        2,
        &[(1, "plan"), (1, "plane"), (2, "planet"), (1, "plant")],
    );
    check("ton", &["in", "up", "ten"], 2, &[(2, "in"), (1, "ten")]);
}

fn test_nothing_is_similar() {
    check("giraffe", &WORDS, 2, &[]);
}

fn test_an_empty_trie() {
    check("ten", &[], 2, &[]);
}

fn main() {
    run_tests![
        test_the_word_itself,
        test_one_change,
        test_two_changes,
        test_nothing_is_similar,
        test_an_empty_trie,
    ];
}
