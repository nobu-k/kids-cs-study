#[track_caller]
fn check(text: &str, shift: u8, expected: &str) {
    let what = format!("shift_text({text:?}, {shift})");
    check_equal(&what, shift_text(text, shift).as_str(), expected);
}

fn test_caesar() {
    check("attack at dawn", 3, "dwwdfn dw gdzq");
}

fn test_after_z_comes_a() {
    check("xyz", 1, "yza");
    check("xyz", 25, "wxy");
}

fn test_other_characters() {
    check("no, 3 times!", 1, "op, 3 ujnft!");
}

fn test_there_and_back() {
    let secret = shift_text("a secret message", 11);
    check(&secret, 26 - 11, "a secret message");
}

fn main() {
    run_tests![
        test_caesar,
        test_after_z_comes_a,
        test_other_characters,
        test_there_and_back,
    ];
}
