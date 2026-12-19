def check(text: str, expected: Code) -> None:
    code = compile_expression(parse_one(text))
    check_equal(f"the code for {text}", code, expected)


def test_a_number_and_a_name():
    check("7", [("push", 7)])
    check("x", [("load", "x")])


def test_an_operation():
    check("x - 1", [("load", "x"), ("push", 1), ("calculate", "-")])


def test_the_left_side_is_an_operation():
    expected = [("push", 2), ("push", 3), ("calculate", "+"), ("load", "x"), ("calculate", "*")]
    check("(2 + 3) * x", expected)


def test_the_right_side_is_an_operation():
    expected = [("push", 2), ("push", 3), ("load", "x"), ("calculate", "*"), ("calculate", "+")]
    check("2 + 3 * x", expected)
