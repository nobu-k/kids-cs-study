#[track_caller]
fn check(line: &str, expected: Vec<String>) {
    let what = format!("split_line({line:?})");
    check_equal(&what, split_line(line), expected);
}

fn test_simple_words() {
    check(
        "copy a.txt b.txt",
        vec!["copy".to_string(), "a.txt".to_string(), "b.txt".to_string()],
    );
}

fn test_a_name_with_a_space() {
    check(
        "copy \"my letter.txt\" backup",
        vec![
            "copy".to_string(),
            "my letter.txt".to_string(),
            "backup".to_string(),
        ],
    );
}

fn test_several_spaces() {
    check("  list   -l ", vec!["list".to_string(), "-l".to_string()]);
}

fn test_marks_in_the_middle_of_a_word() {
    check(
        "open my\" \"letter.txt",
        vec!["open".to_string(), "my letter.txt".to_string()],
    );
}

fn test_an_empty_line() {
    check("", vec![]);
}

fn main() {
    run_tests![
        test_simple_words,
        test_a_name_with_a_space,
        test_several_spaces,
        test_marks_in_the_middle_of_a_word,
        test_an_empty_line,
    ];
}
