const WORDS: [&str; 4] = ["in", "tea", "ten", "to"];

/// Compares the letters that can follow after `text`.
#[track_caller]
fn check(text: &str, expected: Option<&str>) {
    let trie = trie_of(&WORDS);
    let result = trie
        .find_node(text)
        .map(|node| node.children.keys().collect::<String>());
    let what = format!("the children of find_node({text:?}) with the words {WORDS:?}");
    check_equal(&what, result.as_deref(), expected);
}

fn test_some_letters() {
    check("te", Some("an"));
    check("t", Some("eo"));
}

fn test_the_end_of_a_word() {
    check("ten", Some(""));
}

fn test_no_letters_lead_to_the_root() {
    check("", Some("it"));
}

fn test_no_such_node() {
    check("tx", None);
    check("x", None);
}

fn test_too_many_letters() {
    check("tent", None);
}

fn main() {
    run_tests![
        test_some_letters,
        test_the_end_of_a_word,
        test_no_letters_lead_to_the_root,
        test_no_such_node,
        test_too_many_letters,
    ];
}
