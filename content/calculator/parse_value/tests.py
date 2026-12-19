def test_a_number():
    check_equal("the class of parse_value('12')", type(parse_value("12")), Number)
    check_equal("parse_value('12')", describe(parse_value("12")), "12")
    check_equal("parse_value('3.5')", describe(parse_value("3.5")), "3.5")


def test_a_name():
    check_equal("the class of parse_value('price')", type(parse_value("price")), Name)
    check_equal("parse_value('price')", describe(parse_value("price")), "price")


def test_a_sign_is_a_mistake():
    check_raises("parse_value('*')", ValueError, lambda: parse_value("*"))
    check_raises("parse_value(')')", ValueError, lambda: parse_value(")"))


def test_a_number_with_two_points_is_a_mistake():
    check_raises("parse_value('1.2.3')", ValueError, lambda: parse_value("1.2.3"))
