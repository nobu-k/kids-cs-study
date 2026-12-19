def test_a_single_product():
    check_parse(parse_sum, "7", "7")
    check_parse(parse_sum, "2 * 3", "(2 * 3)")


def test_from_the_left_to_the_right():
    check_parse(parse_sum, "10 - 3 - 2", "((10 - 3) - 2)")


def test_products_come_first():
    check_parse(parse_sum, "2 + 3 * 4", "(2 + (3 * 4))")
    check_parse(parse_sum, "2 * 3 + 4", "((2 * 3) + 4)")
    check_parse(parse_sum, "a * b - c / d", "((a * b) - (c / d))")


def test_brackets_come_before_products():
    check_parse(parse_sum, "2 * ( 3 + 4 )", "(2 * (3 + 4))")
    check_parse(parse_sum, "( 1 + 2 ) * ( 3 - 4 )", "((1 + 2) * (3 - 4))")


def test_a_bracket_ends_the_sum():
    check_parse(parse_sum, "1 + 2 ) * 3", "(1 + 2)", rest=") * 3")


def test_a_missing_product():
    check_raises("parse_sum(['2', '+'])", ValueError, lambda: parse_sum(["2", "+"]))
