fn test_a_single_factor() {
    check_parse(parse_product, "7", "7", "");
}

fn test_two_factors() {
    check_parse(parse_product, "2 * x", "(2 * x)", "");
}

fn test_from_the_left_to_the_right() {
    check_parse(parse_product, "8 / 4 / 2", "((8 / 4) / 2)", "");
    check_parse(parse_product, "2 * 3 / 4 * 5", "(((2 * 3) / 4) * 5)", "");
}

fn test_a_sum_is_not_part_of_the_product() {
    check_parse(parse_product, "2 * 3 + 4", "(2 * 3)", "+ 4");
}

fn test_brackets() {
    check_parse(parse_product, "2 * ( 3 + 4 )", "(2 * (3 + 4))", "");
}

fn test_a_missing_factor() {
    let mut words = VecDeque::from(["2".to_owned(), "*".to_owned()]);
    let is_mistake = parse_product(&mut words).is_err();
    check_equal(
        "parse_product of \"2 *\" returns an error",
        is_mistake,
        true,
    );
}

fn main() {
    run_tests![
        test_a_single_factor,
        test_two_factors,
        test_from_the_left_to_the_right,
        test_a_sum_is_not_part_of_the_product,
        test_brackets,
        test_a_missing_factor,
    ];
}
