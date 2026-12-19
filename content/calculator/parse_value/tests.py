def test_a_number():
    result = parse_value("12")
    check_equal("parse_value('12') is a Number", isinstance(result, Number), True)
    check_equal("its value", result.value, 12)
    check_equal("the value of parse_value('3.5')", parse_value("3.5").value, 3.5)


def test_a_name():
    result = parse_value("price")
    check_equal("parse_value('price') is a Name", isinstance(result, Name), True)
    check_equal("its name", result.name, "price")


def test_a_sign_is_a_mistake():
    check_raises("parse_value('*')", ValueError, lambda: parse_value("*"))
    check_raises("parse_value(')')", ValueError, lambda: parse_value(")"))


def test_a_number_with_two_points_is_a_mistake():
    check_raises("parse_value('1.2.3')", ValueError, lambda: parse_value("1.2.3"))
