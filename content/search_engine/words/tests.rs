#[track_caller]
fn check(text: &str, expected: Vec<String>) {
    let what = format!("words({text:?})");
    check_equal(&what, words(text), expected);
}

fn test_a_sentence() {
    check(
        "Call me Ishmael.",
        vec!["call".to_string(), "me".to_string(), "ishmael".to_string()],
    );
}

fn test_several_signs_in_a_row() {
    check(
        "Wait... what?! A whale -- there!",
        vec![
            "wait".to_string(),
            "what".to_string(),
            "a".to_string(),
            "whale".to_string(),
            "there".to_string(),
        ],
    );
}

fn test_digits_belong_to_words() {
    check(
        "20,000 leagues in 1870",
        vec![
            "20".to_string(),
            "000".to_string(),
            "leagues".to_string(),
            "in".to_string(),
            "1870".to_string(),
        ],
    );
}

fn test_letters_from_everywhere() {
    check(
        "Čapek & Sōseki",
        vec!["čapek".to_string(), "sōseki".to_string()],
    );
}

fn test_no_words() {
    check("?!", vec![]);
    check("", vec![]);
}

fn main() {
    run_tests![
        test_a_sentence,
        test_several_signs_in_a_row,
        test_digits_belong_to_words,
        test_letters_from_everywhere,
        test_no_words,
    ];
}
