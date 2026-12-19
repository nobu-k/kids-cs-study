#[track_caller]
fn check_mistake(text: &str) {
    let mut words: VecDeque<String> = text.split_whitespace().map(str::to_owned).collect();
    let is_mistake = parse_factor(&mut words).is_err();
    check_equal(
        &format!("parse_factor of {text:?} returns an error"),
        is_mistake,
        true,
    );
}

fn test_a_number() {
    check_parse(parse_factor, "12", "12", "");
    check_parse(parse_factor, "3.5", "3.5", "");
}

fn test_a_name() {
    check_parse(parse_factor, "price", "price", "");
}

fn test_the_other_words_are_left() {
    check_parse(parse_factor, "2 * 3", "2", "* 3");
}

fn test_brackets() {
    check_parse(parse_factor, "( 3 + 4 )", "(3 + 4)", "");
    check_parse(parse_factor, "( 3 + 4 ) * 2", "(3 + 4)", "* 2");
}

fn test_brackets_in_brackets() {
    check_parse(parse_factor, "( ( 5 ) )", "5", "");
    check_parse(parse_factor, "( 2 * ( 3 - 1 ) )", "(2 * (3 - 1))", "");
}

fn test_mistakes() {
    check_mistake("");
    check_mistake("* 2");
    check_mistake("( 2");
}

fn main() {
    run_tests![
        test_a_number,
        test_a_name,
        test_the_other_words_are_left,
        test_brackets,
        test_brackets_in_brackets,
        test_mistakes,
    ];
}
