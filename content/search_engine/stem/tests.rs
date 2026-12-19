#[track_caller]
fn check(word: &str, expected: &str) {
    let what = format!("stem({word:?})");
    check_equal(&what, stem(word), expected);
}

fn test_three_forms_of_one_word() {
    check("hunting", "hunt");
    check("hunted", "hunt");
    check("hunts", "hunt");
    check("hunt", "hunt");
}

fn test_too_short() {
    check("sing", "sing");
    check("red", "red");
    check("is", "is");
}

fn test_the_longest_ending_that_fits() {
    check("boxes", "box");
    check("uses", "use");
}

fn test_no_ending() {
    check("whale", "whale");
}

fn main() {
    run_tests![
        test_three_forms_of_one_word,
        test_too_short,
        test_the_longest_ending_that_fits,
        test_no_ending,
    ];
}
