#[track_caller]
fn check(commands: &str, expected: &[&str]) {
    let commands: Vec<&str> = commands.split_whitespace().collect();
    check_equal(
        &format!("final_text({commands:?})"),
        final_text(&commands),
        expected.to_vec(),
    );
}

fn test_only_words() {
    check("good morning", &["good", "morning"]);
}

fn test_undo() {
    check("good morning undo", &["good"]);
    check("good morning undo night", &["good", "night"]);
}

fn test_undo_several_times() {
    check("a b c undo undo", &["a"]);
}

fn test_redo() {
    check("a b c undo undo redo", &["a", "b"]);
    check("a b c undo undo redo redo", &["a", "b", "c"]);
}

fn test_nothing_to_undo() {
    check("undo a undo undo b", &["b"]);
}

fn test_nothing_to_redo() {
    check("a redo b", &["a", "b"]);
}

fn test_no_redo_after_a_new_word() {
    check("good morning undo undo redo night redo", &["good", "night"]);
}

fn main() {
    run_tests![
        test_only_words,
        test_undo,
        test_undo_several_times,
        test_redo,
        test_nothing_to_undo,
        test_nothing_to_redo,
        test_no_redo_after_a_new_word,
    ];
}
