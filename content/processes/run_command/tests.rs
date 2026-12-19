#[track_caller]
fn check(words: &[&str], lines: &[Line], expected: Vec<Line>) {
    let what = format!("run_command(&{words:?}, &{lines:?})");
    check_equal(&what, run_command(words, lines), expected);
}

fn test_sort() {
    check(&["sort"], &["dog", "cat", "ant"], vec!["ant", "cat", "dog"]);
}

fn test_head() {
    check(&["head", "2"], &["dog", "cat", "ant"], vec!["dog", "cat"]);
    check(&["head", "9"], &["dog"], vec!["dog"]);
}

fn test_uniq_looks_only_at_neighbors() {
    check(
        &["uniq"],
        &["a", "a", "b", "b", "b", "a"],
        vec!["a", "b", "a"],
    );
}

fn test_grep() {
    check(
        &["grep", "ca"],
        &["cat", "dog", "scar"],
        vec!["cat", "scar"],
    );
}

fn test_no_lines() {
    check(&["sort"], &[], vec![]);
    check(&["uniq"], &[], vec![]);
}

fn main() {
    run_tests![
        test_sort,
        test_head,
        test_uniq_looks_only_at_neighbors,
        test_grep,
        test_no_lines,
    ];
}
