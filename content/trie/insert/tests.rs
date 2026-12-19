#[track_caller]
fn check(words: &[&str], expected: &[&str]) {
    let mut trie = Trie::new();
    for word in words {
        trie.insert(word);
    }
    let expected: Vec<String> = expected.iter().map(|text| text.to_string()).collect();
    check_equal(
        &format!("the nodes after inserting {words:?}"),
        describe(&trie.root, ""),
        expected,
    );
}

fn test_one_word() {
    check(&["to"], &["t", "to*"]);
}

fn test_words_with_the_same_beginning() {
    check(&["tea", "ten"], &["t", "te", "tea*", "ten*"]);
}

fn test_the_example() {
    check(
        &["in", "tea", "ten", "to"],
        &["i", "in*", "t", "te", "tea*", "ten*", "to*"],
    );
}

fn test_a_word_that_begins_with_another_one() {
    check(&["tea", "team"], &["t", "te", "tea*", "team*"]);
}

fn test_a_word_that_is_the_beginning_of_another_one() {
    check(&["team", "tea"], &["t", "te", "tea*", "team*"]);
}

fn test_the_same_word_twice() {
    check(&["to", "to"], &["t", "to*"]);
}

fn main() {
    run_tests![
        test_one_word,
        test_words_with_the_same_beginning,
        test_the_example,
        test_a_word_that_begins_with_another_one,
        test_a_word_that_is_the_beginning_of_another_one,
        test_the_same_word_twice,
    ];
}
