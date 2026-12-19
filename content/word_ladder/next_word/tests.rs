#[track_caller]
fn check(words: &[&str], goal: &str, word: &str, expected: Option<&str>) {
    let index = index_of(words);
    let steps = steps_to(&index, goal);
    let what = format!("next_word(&index, &steps_to_{goal}, {word:?})");
    let result = next_word(&index, &steps, word);
    check_equal(&what, result.as_deref(), expected);
}

fn test_a_single_way() {
    check(&["cat", "cot", "dot"], "dot", "cat", Some("cot"));
    check(&["cat", "cot", "dot"], "dot", "cot", Some("dot"));
}

fn test_the_goal() {
    check(&["cat", "cot", "dot"], "dot", "dot", None);
}

fn test_the_shorter_way() {
    // From "cat", "bat" leads away from the goal.
    let words = ["bat", "cat", "cot", "cog", "dog"];
    check(&words, "dog", "cat", Some("cot"));
}

fn test_many_words() {
    let index = index_of(&words());
    let steps = steps_to(&index, "warm");
    for (word, &count) in &steps {
        if word != "warm" {
            let next = next_word(&index, &steps, word);
            let what = format!("the steps after next_word(&index, &steps, {word:?})");
            let after = next.and_then(|next| steps.get(&next).copied());
            check_equal(&what, after, Some(count - 1));
        }
    }
}

fn main() {
    run_tests![
        test_a_single_way,
        test_the_goal,
        test_the_shorter_way,
        test_many_words,
    ];
}
