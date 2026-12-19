#[track_caller]
fn check(column: &[&str], expected: (Vec<&str>, Vec<usize>)) {
    let what = format!("use_dictionary(&{column:?})");
    check_equal(&what, use_dictionary(column), expected);
}

fn test_three_genres() {
    check(
        &[
            "novel",
            "science fiction",
            "novel",
            "poem",
            "science fiction",
        ],
        (
            vec!["novel", "science fiction", "poem"],
            vec![0, 1, 0, 2, 1],
        ),
    );
}

fn test_all_are_equal() {
    check(&["x", "x", "x"], (vec!["x"], vec![0, 0, 0]));
}

fn test_all_are_different() {
    check(&["c", "a", "b"], (vec!["c", "a", "b"], vec![0, 1, 2]));
}

fn test_an_empty_column() {
    check(&[], (vec![], vec![]));
}

fn main() {
    run_tests![
        test_three_genres,
        test_all_are_equal,
        test_all_are_different,
        test_an_empty_column,
    ];
}
