#[track_caller]
fn check(word: &str, expected: &[&str]) {
    // The order does not matter, so the test sorts the result.
    let mut result = neighbors(&index_of(&words()), word);
    result.sort();
    let what = format!("neighbors(&index, {word:?}), sorted by the test");
    let expected = expected.iter().map(|word| word.to_string()).collect();
    check_equal(&what, result, expected);
}

fn test_several_neighbors() {
    check("cold", &["bold", "cord", "gold"]);
    check("cord", &["card", "cold", "core", "corn", "word"]);
}

fn test_no_neighbors() {
    check("echo", &[]);
}

fn test_a_word_that_is_not_in_the_list() {
    check("told", &["bold", "cold", "gold"]);
    check("zzzz", &[]);
}

fn main() {
    run_tests![
        test_several_neighbors,
        test_no_neighbors,
        test_a_word_that_is_not_in_the_list,
    ];
}
