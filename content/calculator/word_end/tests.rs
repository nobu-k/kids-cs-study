#[track_caller]
fn check(text: &str, start: usize, expected: usize) {
    let letters: Vec<char> = text.chars().collect();
    let what = format!("word_end of {text:?} from {start}");
    check_equal(&what, word_end(&letters, start), expected);
}

fn test_a_number() {
    check("12 + 345", 0, 2);
    check("12 + 345", 5, 8);
}

fn test_a_number_with_a_point() {
    check("3.25-x", 0, 4);
}

fn test_a_name() {
    check("price*12", 0, 5);
}

fn test_a_sign() {
    check("price*12", 5, 6);
    check("((1))", 0, 1);
    check("((1))", 4, 5);
}

fn test_a_number_before_a_name() {
    check("12x", 0, 2);
    check("x12", 0, 1);
}

fn main() {
    run_tests![
        test_a_number,
        test_a_number_with_a_point,
        test_a_name,
        test_a_sign,
        test_a_number_before_a_name,
    ];
}
