def check(text: str, expected: int) -> None:
    result = evaluate(parse_one(text), state_with(x=5, y=2))
    check_equal(f"the value of {text} with x = 5 and y = 2", result, expected)


def test_a_number():
    check("12", 12)


def test_a_variable():
    check("x", 5)


def test_an_operation():
    check("x + 1", 6)
    check("y * 10", 20)


def test_a_larger_tree():
    check("(x - y) * (x + y)", 21)
    check("x * x - y * y", 21)


def test_a_comparison():
    check("x > y", 1)
    check("x + 1 < y", 0)
