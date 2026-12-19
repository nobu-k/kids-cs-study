fn test_the_example() {
    let words: Vec<&str> = "the fox likes the river . the fox sleeps ."
        .split(' ')
        .collect();
    let result = count_followers(&words);
    let expected = BTreeMap::from([("fox", 2), ("river", 1)]);
    check_equal("the followers of the", result["the"].clone(), expected);
    let expected = BTreeMap::from([("likes", 1), ("sleeps", 1)]);
    check_equal("the followers of fox", result["fox"].clone(), expected);
}

fn test_the_whole_result() {
    let expected = Counts::from([
        ("a", BTreeMap::from([("b", 2)])),
        ("b", BTreeMap::from([("a", 1)])),
    ]);
    let result = count_followers(&["a", "b", "a", "b"]);
    check_equal(
        "count_followers(&[\"a\", \"b\", \"a\", \"b\"])",
        result,
        expected,
    );
}

fn test_the_story() {
    let count = count_followers(&story())["the"]["fox"];
    check_equal("how often fox follows the in the story", count, 6);
}

fn test_nothing_to_count() {
    check_equal(
        "count_followers(&[\"a\"])",
        count_followers(&["a"]),
        Counts::new(),
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_the_whole_result,
        test_the_story,
        test_nothing_to_count,
    ];
}
