#[track_caller]
fn check(words: &[&str], goal: &str, expected: &[(&str, usize)]) {
    let steps = steps_to(&index_of(words), goal);
    let expected = expected
        .iter()
        .map(|&(word, count)| (word.to_string(), count));
    check_equal(
        &format!("steps_to(&index, {goal:?})"),
        steps,
        expected.collect(),
    );
}

fn test_three_words() {
    check(
        &["cat", "cot", "dot"],
        "dot",
        &[("dot", 0), ("cot", 1), ("cat", 2)],
    );
}

fn test_words_that_cannot_reach_the_goal() {
    check(&["cat", "cot", "pig"], "cat", &[("cat", 0), ("cot", 1)]);
}

fn test_the_fewest_steps_count() {
    // There is a long and a short way from "cat" to "dog".
    let words = ["cat", "bat", "bag", "bog", "cot", "cog", "dog"];
    let steps = steps_to(&index_of(&words), "dog");
    check_equal("the steps from \"cat\" to \"dog\"", steps["cat"], 3);
}

fn test_many_words() {
    let steps = steps_to(&index_of(&words()), "warm");
    for (word, expected) in [
        ("warm", 0),
        ("ward", 1),
        ("card", 2),
        ("cord", 3),
        ("cold", 4),
    ] {
        let what = format!("the steps from {word:?} to \"warm\"");
        check_equal(&what, steps[word], expected);
    }
    check_equal("the number of words found", steps.len(), words().len() - 1);
}

fn main() {
    run_tests![
        test_three_words,
        test_words_that_cannot_reach_the_goal,
        test_the_fewest_steps_count,
        test_many_words,
    ];
}
