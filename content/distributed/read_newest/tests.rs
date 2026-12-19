#[track_caller]
fn check(answers: &[(u32, &str)], written: usize, computers: usize, expected: Option<&str>) {
    let what = format!("read_newest(&{answers:?}, {written}, {computers})");
    check_equal(&what, read_newest(answers, written, computers), expected);
}

fn test_three_and_three() {
    check(&[(1, "old"), (2, "new"), (1, "old")], 3, 5, Some("new"));
}

fn test_too_few_answers() {
    check(&[(1, "old"), (1, "old")], 3, 5, None);
}

fn test_written_everywhere() {
    check(&[(7, "new")], 5, 5, Some("new"));
}

fn test_several_old_versions() {
    check(&[(2, "b"), (9, "i"), (1, "a"), (5, "e")], 2, 5, Some("i"));
}

fn main() {
    run_tests![
        test_three_and_three,
        test_too_few_answers,
        test_written_everywhere,
        test_several_old_versions,
    ];
}
