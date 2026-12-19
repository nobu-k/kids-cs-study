#[track_caller]
fn check(mode: u32, expected: String) {
    let what = format!("mode_text({mode:?})");
    check_equal(&what, mode_text(mode), expected);
}

fn test_all_and_nothing() {
    check(511, "rwxrwxrwx".to_string());
    check(0, "---------".to_string());
}

fn test_a_program_of_a_group() {
    check(488, "rwxr-x---".to_string());
}

fn test_a_text_that_everybody_can_read() {
    check(420, "rw-r--r--".to_string());
}

fn test_only_one_bit() {
    check(1, "--------x".to_string());
    check(256, "r--------".to_string());
}

fn main() {
    run_tests![
        test_all_and_nothing,
        test_a_program_of_a_group,
        test_a_text_that_everybody_can_read,
        test_only_one_bit,
    ];
}
