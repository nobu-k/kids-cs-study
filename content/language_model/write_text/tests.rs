fn counts(entries: &[(&'static str, &[(&'static str, usize)])]) -> Counts<'static> {
    let entry = |&(word, followers): &(&'static str, &[(&'static str, usize)])| {
        (word, followers.iter().copied().collect())
    };
    entries.iter().map(entry).collect()
}

fn test_some_stories() {
    let story = story();
    let counts = count_followers(&story);
    for seed in 1..6 {
        let numbers = random_numbers(14, 1000000, seed);
        println!("      {}", write_text(&counts, "the", &numbers));
    }
    let text = write_text(&counts, "the", &random_numbers(14, 1000000, 1));
    check_equal("the number of words", text.split(' ').count(), 15);
}

fn test_a_small_model() {
    let counts = counts(&[
        ("a", &[("b", 1), ("c", 3)]),
        ("b", &[("a", 1)]),
        ("c", &[("b", 2)]),
    ]);
    let result = write_text(&counts, "a", &[0, 0, 1, 1, 7]);
    let what = "write_text(&counts, \"a\", &[0, 0, 1, 1, 7])";
    check_equal(what, result.as_str(), "a b a c b a");
}

fn test_large_numbers() {
    let counts = counts(&[("a", &[("b", 1), ("a", 3)]), ("b", &[("a", 5)])]);
    let result = write_text(&counts, "a", &[4, 7, 100]);
    check_equal(
        "write_text(&counts, \"a\", &[4, 7, 100])",
        result.as_str(),
        "a a b a",
    );
}

fn test_no_new_words() {
    let result = write_text(&counts(&[("a", &[("a", 1)])]), "a", &[]);
    check_equal("write_text(&counts, \"a\", &[])", result.as_str(), "a");
}

fn main() {
    run_tests![
        test_some_stories,
        test_a_small_model,
        test_large_numbers,
        test_no_new_words,
    ];
}
