#[track_caller]
fn check(a: &str, b: &str, expected: bool) {
    let what = format!("is_one_step({a:?}, {b:?})");
    check_equal(&what, is_one_step(a, b), expected);
}

fn test_one_letter_is_different() {
    check("cold", "cord", true);
    check("cold", "bold", true);
    check("word", "wore", true);
}

fn test_several_letters_are_different() {
    check("cold", "card", false);
    check("cold", "warm", false);
}

fn test_the_same_word() {
    check("cold", "cold", false);
}

fn test_the_same_letters_in_another_order() {
    check("salt", "slat", false);
}

fn test_different_lengths() {
    check("cold", "colds", false);
    check("old", "cold", false);
    check("cold", "cords", false);
}

fn main() {
    run_tests![
        test_one_letter_is_different,
        test_several_letters_are_different,
        test_the_same_word,
        test_the_same_letters_in_another_order,
        test_different_lengths,
    ];
}
