#[track_caller]
fn check(token: &str, expected: Value) {
    let what = format!("read_value({token:?})");
    check_equal(&what, read_value(token), expected);
}

fn test_a_number() {
    check("1815", Number(1815));
}

fn test_a_text() {
    check("'Emma'", text("Emma"));
    check("'science fiction'", text("science fiction"));
}

fn test_digits_in_quotation_marks() {
    check("'1815'", text("1815"));
}

fn test_an_empty_text() {
    check("''", text(""));
}

fn main() {
    run_tests![
        test_a_number,
        test_a_text,
        test_digits_in_quotation_marks,
        test_an_empty_text,
    ];
}
