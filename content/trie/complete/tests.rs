const WORDS: [&str; 5] = ["in", "tea", "team", "ten", "to"];

#[track_caller]
fn check(beginning: &str, expected: &[&str]) {
    let what = format!("complete({beginning:?}) with the words {WORDS:?}");
    let expected: Vec<String> = expected.iter().map(|word| word.to_string()).collect();
    check_equal(&what, trie_of(&WORDS).complete(beginning), expected);
}

fn test_some_letters() {
    check("te", &["tea", "team", "ten"]);
    check("i", &["in"]);
}

fn test_a_complete_word() {
    check("tea", &["tea", "team"]);
    check("to", &["to"]);
}

fn test_no_such_word() {
    check("x", &[]);
    check("tex", &[]);
}

fn test_no_letters() {
    check("", &WORDS);
}

fn main() {
    run_tests![
        test_some_letters,
        test_a_complete_word,
        test_no_such_word,
        test_no_letters,
    ];
}
