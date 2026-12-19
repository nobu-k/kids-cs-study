const WORDS: [&str; 4] = ["in", "tea", "team", "to"];

#[track_caller]
fn check(word: &str, expected: bool) {
    let what = format!("contains({word:?}) with the words {WORDS:?}");
    check_equal(&what, trie_of(&WORDS).contains(word), expected);
}

fn test_words_in_the_trie() {
    check("in", true);
    check("team", true);
}

fn test_a_word_inside_of_another_one() {
    check("tea", true);
}

fn test_only_the_beginning_of_a_word() {
    check("te", false);
    check("i", false);
}

fn test_unknown_letters() {
    check("tx", false);
    check("inn", false);
}

fn test_no_letters() {
    check("", false);
}

fn test_an_empty_trie() {
    check_equal(
        "contains(\"a\") without words",
        Trie::new().contains("a"),
        false,
    );
}

fn main() {
    run_tests![
        test_words_in_the_trie,
        test_a_word_inside_of_another_one,
        test_only_the_beginning_of_a_word,
        test_unknown_letters,
        test_no_letters,
        test_an_empty_trie,
    ];
}
