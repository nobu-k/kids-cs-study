#[track_caller]
fn check(texts: &[Vec<&str>], expected: BTreeMap<&str, Vec<usize>>) {
    let what = format!("build_index(&{texts:?})");
    check_equal(&what, build_index(texts), expected);
}

fn test_three_texts() {
    check(
        &[
            vec!["the", "white", "whale"],
            vec!["the", "ship", "and", "the", "sea"],
            vec!["the", "whale", "and", "the", "ship"],
        ],
        BTreeMap::from([
            ("the", vec![0, 1, 2]),
            ("white", vec![0]),
            ("whale", vec![0, 2]),
            ("ship", vec![1, 2]),
            ("and", vec![1, 2]),
            ("sea", vec![1]),
        ]),
    );
}

fn test_a_word_that_is_repeated() {
    check(
        &[vec!["no", "no", "no"], vec!["yes", "no"]],
        BTreeMap::from([("no", vec![0, 1]), ("yes", vec![1])]),
    );
}

fn test_an_empty_text() {
    check(&[vec![], vec!["a"]], BTreeMap::from([("a", vec![1])]));
}

fn test_no_texts() {
    check(&[], BTreeMap::from([]));
}

fn main() {
    run_tests![
        test_three_texts,
        test_a_word_that_is_repeated,
        test_an_empty_text,
        test_no_texts,
    ];
}
