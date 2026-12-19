def check(expression: str, expected: int) -> None:
    check_equal(f"the value of {expression}", evaluate_postfix(words(expression)), expected)


def test_one_number():
    check("42", 42)


def test_one_operator():
    check("3 4 +", 7)
    check("3 4 *", 12)


def test_order_of_the_operands():
    check("9 4 -", 5)
    check("4 9 -", -5)


def test_several_operators():
    check("3 4 + 2 *", 14)
    check("3 4 2 * +", 11)
    check("10 2 3 * - 4 -", 0)


def test_deep_stack():
    check("1 2 3 4 5 + + + +", 15)
