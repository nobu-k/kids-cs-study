#[track_caller]
fn check(words: &[&str]) {
    let mut expected: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    expected.sort();
    check_equal(
        &format!("words() after inserting {words:?}"),
        trie_of(words).words(),
        expected,
    );
}

fn test_the_example() {
    check(&["in", "tea", "ten", "to"]);
}

fn test_the_order_of_inserting_does_not_matter() {
    check(&["to", "ten", "in", "tea"]);
}

fn test_a_word_inside_of_another_one() {
    check(&["team", "tea", "teamwork"]);
}

fn test_an_empty_trie() {
    check(&[]);
}

fn test_many_words() {
    check(&[
        "xot", "bad", "xan", "ked", "bot", "xen", "kan", "bed", "kot",
    ]);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_order_of_inserting_does_not_matter,
        test_a_word_inside_of_another_one,
        test_an_empty_trie,
        test_many_words,
    ];
}
