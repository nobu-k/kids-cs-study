#[track_caller]
fn check(text: &str, codes: &HashMap<char, String>, expected: &str) {
    check_equal(
        &format!("encode({text:?}, &{codes:?})"),
        encode(text, codes).as_str(),
        expected,
    );
}

fn test_the_example() {
    check("abracadabra", &sample_codes(), "01101110100010101101110");
}

fn test_one_letter() {
    check("d", &sample_codes(), "101");
}

fn test_other_codes() {
    let codes = HashMap::from([('x', "1".to_owned()), ('y', "0".to_owned())]);
    check("xyx", &codes, "101");
}

fn test_an_empty_text() {
    check("", &sample_codes(), "");
}

fn main() {
    run_tests![
        test_the_example,
        test_one_letter,
        test_other_codes,
        test_an_empty_text,
    ];
}
