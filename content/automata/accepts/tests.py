EVEN_ONES = {("even", "0"): "even", ("even", "1"): "odd", ("odd", "0"): "odd", ("odd", "1"): "even"}


def check(accepting: list[str], text: str, expected: bool) -> None:
    result = accepts(EVEN_ONES, "even", accepting, text)
    check_equal(f"accepts(EVEN_ONES, 'even', {accepting}, {text!r})", result, expected)


def test_even():
    check(["even"], "1001", True)
    check(["even"], "0", True)


def test_odd():
    check(["even"], "10110", False)
    check(["even"], "1", False)


def test_an_empty_text():
    check(["even"], "", True)


def test_other_accepting_states():
    check(["odd"], "1", True)
    check(["odd", "even"], "1", True)
    check([], "1", False)
