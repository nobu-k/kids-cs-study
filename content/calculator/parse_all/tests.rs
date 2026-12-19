fn test_whole_expressions() {
    check_parse(parse_all, "2 + 3 * 4", "(2 + (3 * 4))", "");
    check_parse(parse_all, "x", "x", "");
}

#[track_caller]
fn check_mistake(text: &str) {
    let mut words: VecDeque<String> = text.split_whitespace().map(str::to_owned).collect();
    let is_mistake = parse_all(&mut words).is_err();
    let what = format!("parse_all of {text:?} returns an error");
    check_equal(&what, is_mistake, true);
}

fn test_words_that_are_left() {
    check_mistake("2 + 3 4");
    check_mistake("( 1 + 2 ) )");
    check_mistake("x y");
}

fn test_other_mistakes() {
    check_mistake("2 +");
    check_mistake("");
}

fn main() {
    run_tests![
        test_whole_expressions,
        test_words_that_are_left,
        test_other_mistakes,
    ];
}
