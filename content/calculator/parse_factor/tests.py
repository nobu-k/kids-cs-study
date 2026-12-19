def test_a_number():
    check_parse(parse_factor, "12", "12")
    check_parse(parse_factor, "3.5", "3.5")


def test_a_name():
    check_parse(parse_factor, "price", "price")


def test_the_other_words_are_left():
    check_parse(parse_factor, "2 * 3", "2", rest="* 3")


def test_brackets():
    check_parse(parse_factor, "( 3 + 4 )", "(3 + 4)")
    check_parse(parse_factor, "( 3 + 4 ) * 2", "(3 + 4)", rest="* 2")


def test_brackets_in_brackets():
    check_parse(parse_factor, "( ( 5 ) )", "5")
    check_parse(parse_factor, "( 2 * ( 3 - 1 ) )", "(2 * (3 - 1))")


def test_mistakes():
    check_raises("parse_factor([])", ValueError, lambda: parse_factor([]))
    check_raises("parse_factor(['*', '2'])", ValueError, lambda: parse_factor(["*", "2"]))
    check_raises("parse_factor(['(', '2'])", ValueError, lambda: parse_factor(["(", "2"]))
