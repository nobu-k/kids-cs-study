#[track_caller]
fn check(words: &[&str], expected: (Vec<&str>, Option<&str>, Option<&str>)) {
    let what = format!("redirect(&{words:?})");
    check_equal(&what, redirect(words), expected);
}

fn test_both() {
    check(
        &["sort", "<", "names.txt", ">", "sorted.txt"],
        (vec!["sort"], Some("names.txt"), Some("sorted.txt")),
    );
}

fn test_only_the_output() {
    check(
        &["list", "-l", ">", "files.txt"],
        (vec!["list", "-l"], None, Some("files.txt")),
    );
}

fn test_nothing() {
    check(&["list", "-l"], (vec!["list", "-l"], None, None));
}

fn test_in_the_middle_of_the_command() {
    check(
        &["sort", ">", "out", "-r"],
        (vec!["sort", "-r"], None, Some("out")),
    );
}

fn main() {
    run_tests![
        test_both,
        test_only_the_output,
        test_nothing,
        test_in_the_middle_of_the_command,
    ];
}
