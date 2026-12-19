fn test_a_single_product() {
    check_parse(parse_sum, "7", "7", "");
    check_parse(parse_sum, "2 * 3", "(2 * 3)", "");
}

fn test_from_the_left_to_the_right() {
    check_parse(parse_sum, "10 - 3 - 2", "((10 - 3) - 2)", "");
}

fn test_products_come_first() {
    check_parse(parse_sum, "2 + 3 * 4", "(2 + (3 * 4))", "");
    check_parse(parse_sum, "2 * 3 + 4", "((2 * 3) + 4)", "");
    check_parse(parse_sum, "a * b - c / d", "((a * b) - (c / d))", "");
}

fn test_brackets_come_before_products() {
    check_parse(parse_sum, "2 * ( 3 + 4 )", "(2 * (3 + 4))", "");
    check_parse(
        parse_sum,
        "( 1 + 2 ) * ( 3 - 4 )",
        "((1 + 2) * (3 - 4))",
        "",
    );
}

fn test_a_bracket_ends_the_sum() {
    check_parse(parse_sum, "1 + 2 ) * 3", "(1 + 2)", ") * 3");
}

fn test_a_missing_product() {
    let mut words = VecDeque::from(["2".to_owned(), "+".to_owned()]);
    let is_mistake = parse_sum(&mut words).is_err();
    check_equal("parse_sum of \"2 +\" returns an error", is_mistake, true);
}

fn main() {
    run_tests![
        test_a_single_product,
        test_from_the_left_to_the_right,
        test_products_come_first,
        test_brackets_come_before_products,
        test_a_bracket_ends_the_sum,
        test_a_missing_product,
    ];
}
