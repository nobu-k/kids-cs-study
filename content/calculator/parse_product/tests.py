def test_a_single_factor():
    check_parse(parse_product, "7", "7")


def test_two_factors():
    check_parse(parse_product, "2 * x", "(2 * x)")


def test_from_the_left_to_the_right():
    check_parse(parse_product, "8 / 4 / 2", "((8 / 4) / 2)")
    check_parse(parse_product, "2 * 3 / 4 * 5", "(((2 * 3) / 4) * 5)")


def test_a_sum_is_not_part_of_the_product():
    check_parse(parse_product, "2 * 3 + 4", "(2 * 3)", rest="+ 4")


def test_brackets():
    check_parse(parse_product, "2 * ( 3 + 4 )", "(2 * (3 + 4))")


def test_a_missing_factor():
    check_raises("parse_product(['2', '*'])", ValueError, lambda: parse_product(["2", "*"]))
