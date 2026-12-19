def check(line: str, variables: dict[str, float], expected: float) -> None:
    check_equal(f"run_line({line!r}, {variables})", run_line(line, dict(variables)), expected)


def test_a_calculation():
    check("2 * (3 + 4)", {}, 14)
    check("10 - 4 / 2 - 3", {}, 5)


def test_using_a_variable():
    check("x * x", {"x": 5}, 25)


def test_storing_a_variable():
    variables = {}
    check_equal("run_line('x = 2 + 3', {})", run_line("x = 2 + 3", variables), 5)
    check_equal("the variables after that", variables, {"x": 5})


def test_changing_a_variable():
    variables: dict[str, float] = {"x": 5}
    run_line("x = x + 1", variables)
    check_equal("the variables after 'x = x + 1'", variables, {"x": 6})


def test_a_small_program():
    variables = {}
    for line in ["width = 4", "height = 2.5", "area = width * height"]:
        run_line(line, variables)
    check_equal("the variables", variables, {"width": 4, "height": 2.5, "area": 10})


def test_mistakes():
    for line in ["2 + 3 4", "2 +", "(1 + 2", "1 + 2)", "y + 1", ""]:
        check_raises(f"run_line({line!r}, {{}})", ValueError, lambda: run_line(line, {}))


def test_a_mistake_does_not_change_the_variables():
    variables: dict[str, float] = {"x": 5}
    check_raises("run_line('x = y', {'x': 5})", ValueError, lambda: run_line("x = y", variables))
    check_equal("the variables after that", variables, {"x": 5})
