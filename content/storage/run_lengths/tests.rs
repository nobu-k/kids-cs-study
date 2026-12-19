#[track_caller]
fn check(column: &[&str], expected: Vec<(&str, usize)>) {
    let what = format!("run_lengths(&{column:?})");
    check_equal(&what, run_lengths(column), expected);
}

fn test_three_runs() {
    check(
        &["novel", "novel", "novel", "poem", "novel", "novel"],
        vec![("novel", 3), ("poem", 1), ("novel", 2)],
    );
}

fn test_nothing_is_repeated() {
    check(&["a", "b", "a"], vec![("a", 1), ("b", 1), ("a", 1)]);
}

fn test_one_value() {
    check(&["x"], vec![("x", 1)]);
}

fn test_all_are_equal() {
    check(&["Japan", "Japan", "Japan", "Japan"], vec![("Japan", 4)]);
}

fn test_an_empty_column() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_three_runs,
        test_nothing_is_repeated,
        test_one_value,
        test_all_are_equal,
        test_an_empty_column,
    ];
}
