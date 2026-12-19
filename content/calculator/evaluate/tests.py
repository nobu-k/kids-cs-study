def check(expression: Expression, variables: dict[str, float], expected: float) -> None:
    what = f"evaluate of {describe(expression)} with {variables}"
    check_equal(what, evaluate(expression, variables), expected)


def operation(left: Expression, operator: str, right: Expression) -> Operation:
    return Operation(left, operator, right)


def test_a_number():
    check(Number(12), {}, 12)


def test_a_name():
    check(Name("x"), {"x": 5}, 5)


def test_each_operator():
    check(operation(Number(8), "+", Number(2)), {}, 10)
    check(operation(Number(8), "-", Number(2)), {}, 6)
    check(operation(Number(8), "*", Number(2)), {}, 16)
    check(operation(Number(8), "/", Number(2)), {}, 4)


def test_an_operation_on_the_right_side():
    check(operation(Number(2), "*", operation(Number(3), "+", Number(4))), {}, 14)


def test_an_operation_on_the_left_side():
    check(operation(operation(Number(2), "*", Number(3)), "+", Number(4)), {}, 10)


def test_names_in_an_operation():
    check(operation(Name("a"), "-", operation(Name("b"), "/", Number(4))), {"a": 10, "b": 8}, 8)


def test_an_unknown_name():
    expression = operation(Number(1), "+", Name("y"))
    check_raises("evaluate of (1 + y) without variables", ValueError, lambda: evaluate(expression, {}))
