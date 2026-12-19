#[track_caller]
fn check(keys: &[&str], step: usize, expected: Vec<(&str, usize)>) {
    let what = format!("sparse_index(&{keys:?}, {step:?})");
    check_equal(&what, sparse_index(keys, step), expected);
}

fn test_seven_animals() {
    check(
        &["ant", "bee", "cat", "cow", "dog", "eel", "fox"],
        3,
        vec![("ant", 0), ("cow", 3), ("fox", 6)],
    );
}

fn test_every_key() {
    check(&["a", "b"], 1, vec![("a", 0), ("b", 1)]);
}

fn test_a_step_that_is_too_large() {
    check(&["a", "b", "c"], 10, vec![("a", 0)]);
}

fn test_an_empty_table() {
    check(&[], 2, vec![]);
}

fn main() {
    run_tests![
        test_seven_animals,
        test_every_key,
        test_a_step_that_is_too_large,
        test_an_empty_table,
    ];
}
