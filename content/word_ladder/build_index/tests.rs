/// Returns the content of a drawer as text.
#[track_caller]
fn drawer(index: &Index, pattern: &str) -> String {
    let words = index.get(pattern);
    words.expect("a drawer is missing").join(" ")
}

fn test_one_word() {
    let index = build_index(&["no"]);
    check_equal("the number of drawers", index.len(), 2);
    check_equal("index[\"_o\"]", drawer(&index, "_o").as_str(), "no");
    check_equal("index[\"n_\"]", drawer(&index, "n_").as_str(), "no");
}

fn test_words_share_a_drawer() {
    let index = build_index(&["cat", "dog", "cot", "cut"]);
    check_equal(
        "index[\"c_t\"]",
        drawer(&index, "c_t").as_str(),
        "cat cot cut",
    );
    check_equal("index[\"_at\"]", drawer(&index, "_at").as_str(), "cat");
    check_equal("the number of drawers", index.len(), 10);
}

fn test_no_words() {
    check_equal("build_index(&[])", build_index(&[]), Index::new());
}

fn test_many_words() {
    check_equal(
        "the index of many words",
        build_index(&words()),
        index_of(&words()),
    );
}

fn main() {
    run_tests![
        test_one_word,
        test_words_share_a_drawer,
        test_no_words,
        test_many_words,
    ];
}
