/// `words` begins with the most common word.
#[track_caller]
fn check(word: &str, words: &[&str], expected: &[&str]) {
    let ranks: HashMap<&str, usize> = words
        .iter()
        .enumerate()
        .map(|(rank, word)| (*word, rank))
        .collect();
    let what = format!("suggest({word:?}) with the words {words:?}, the most common one first");
    let expected: Vec<String> = expected.iter().map(|word| word.to_string()).collect();
    check_equal(&what, suggest(word, &make_trie(words), &ranks), expected);
}

fn test_a_single_suggestion() {
    check("hose", &["the", "house", "garden"], &["house"]);
}

fn test_the_distance_comes_first() {
    check(
        "hous",
        &["hour", "horse", "house"],
        &["hour", "house", "horse"],
    );
    check(
        "plannt",
        &["plan", "plants", "plant"],
        &["plant", "plan", "plants"],
    );
}

fn test_common_words_come_first() {
    check("yuo", &["you", "your", "duo"], &["duo", "you", "your"]);
    check("tan", &["ten", "can", "tin"], &["ten", "can", "tin"]);
    check("tan", &["tin", "can", "ten"], &["tin", "can", "ten"]);
}

fn test_at_most_three() {
    check("bat", &["cat", "hat", "rat", "mat"], &["cat", "hat", "rat"]);
}

fn test_nothing_is_similar() {
    check("giraffe", &["the", "house"], &[]);
}

fn main() {
    run_tests![
        test_a_single_suggestion,
        test_the_distance_comes_first,
        test_common_words_come_first,
        test_at_most_three,
        test_nothing_is_similar,
    ];
}
