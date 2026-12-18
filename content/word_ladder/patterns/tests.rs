#[track_caller]
fn check(word: &str, expected: &[&str]) {
    let what = format!("patterns({word:?})");
    let expected = expected.iter().map(|pattern| pattern.to_string()).collect();
    check_equal(&what, patterns(word), expected);
}

fn test_a_word_with_four_letters() {
    check("cold", &["_old", "c_ld", "co_d", "col_"]);
}

fn test_a_short_word() {
    check("a", &["_"]);
    check("no", &["_o", "n_"]);
}

fn test_the_same_letter_twice() {
    check("ball", &["_all", "b_ll", "ba_l", "bal_"]);
}

fn main() {
    run_tests![
        test_a_word_with_four_letters,
        test_a_short_word,
        test_the_same_letter_twice,
    ];
}
