def check(line: str, lines: list[str], expected: list[str]) -> None:
    check_equal(f"run_pipeline({line!r}, {lines})", run_pipeline(line, lines), expected)


def test_one_command():
    check("sort", ["b", "a"], ["a", "b"])


def test_different_lines_sorted():
    check("sort | uniq", ["b", "a", "b", "a"], ["a", "b"])


def test_the_order_matters():
    check("uniq | sort", ["b", "a", "b", "a"], ["a", "a", "b", "b"])


def test_four_programs():
    check(
        "grep GET | sort | uniq | head 2",
        ["GET /news", "PUT /cat", "GET /about", "GET /news", "GET /zoo"],
        ["GET /about", "GET /news"],
    )
