def check(expression: str, expected: str) -> None:
    check_equal(f"{expression} in postfix notation", to_postfix(words(expression)), words(expected))


def test_one_number():
    check("42", "42")


def test_one_operator():
    check("3 + 4", "3 4 +")


def test_operators_with_the_same_precedence():
    check("9 - 4 - 2", "9 4 - 2 -")
    check("9 - 4 + 2", "9 4 - 2 +")


def test_operators_with_different_precedence():
    check("3 + 4 * 2", "3 4 2 * +")
    check("3 * 4 + 2", "3 4 * 2 +")
    check("1 + 2 * 3 - 4", "1 2 3 * + 4 -")


def test_brackets():
    check("( 3 + 4 ) * 2", "3 4 + 2 *")
    check("9 - ( 4 - 2 )", "9 4 2 - -")


def test_brackets_in_brackets():
    check("2 * ( 3 + ( 4 - 1 ) * 5 )", "2 3 4 1 - 5 * + *")
