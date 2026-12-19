#[track_caller]
fn check(words: &[&str], removed: &str, expected_result: bool, expected_nodes: &[&str]) {
    let what = format!("remove({removed:?}) with the words {words:?}");
    let mut trie = trie_of(words);
    check_equal(&what, trie.remove(removed), expected_result);
    let expected: Vec<String> = expected_nodes.iter().map(|text| text.to_string()).collect();
    check_equal(
        &format!("the nodes after {what}"),
        describe(&trie.root, ""),
        expected,
    );
}

fn test_the_example() {
    check(&["in", "tea", "to"], "tea", true, &["i", "in*", "t", "to*"]);
}

fn test_another_word_needs_the_nodes() {
    check(&["tea", "team"], "tea", true, &["t", "te", "tea", "team*"]);
}

fn test_a_word_on_the_way_stays() {
    check(&["tea", "teamwork"], "teamwork", true, &["t", "te", "tea*"]);
}

fn test_the_only_word() {
    check(&["to"], "to", true, &[]);
}

fn test_a_word_that_is_not_there() {
    check(&["tea"], "ten", false, &["t", "te", "tea*"]);
    check(&["tea"], "teas", false, &["t", "te", "tea*"]);
}

fn test_only_the_beginning_of_a_word() {
    check(&["tea"], "te", false, &["t", "te", "tea*"]);
}

fn main() {
    run_tests![
        test_the_example,
        test_another_word_needs_the_nodes,
        test_a_word_on_the_way_stays,
        test_the_only_word,
        test_a_word_that_is_not_there,
        test_only_the_beginning_of_a_word,
    ];
}
