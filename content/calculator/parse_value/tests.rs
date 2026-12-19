fn test_a_number() {
    let expected = Ok(Expression::Number(12.0));
    check_equal("parse_value(\"12\")", parse_value("12"), expected);
    let expected = Ok(Expression::Number(3.5));
    check_equal("parse_value(\"3.5\")", parse_value("3.5"), expected);
}

fn test_a_name() {
    let expected = Ok(Expression::Name("price".to_owned()));
    check_equal("parse_value(\"price\")", parse_value("price"), expected);
}

#[track_caller]
fn check_mistake(word: &str) {
    let what = format!("parse_value({word:?}) returns an error");
    check_equal(&what, parse_value(word).is_err(), true);
}

fn test_a_sign_is_a_mistake() {
    check_mistake("*");
    check_mistake(")");
}

fn test_a_number_with_two_points_is_a_mistake() {
    check_mistake("1.2.3");
}

fn main() {
    run_tests![
        test_a_number,
        test_a_name,
        test_a_sign_is_a_mistake,
        test_a_number_with_two_points_is_a_mistake,
    ];
}
