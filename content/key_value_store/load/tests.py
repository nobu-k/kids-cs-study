def check(lines: list[str], expected: dict[str, str]) -> None:
    check_equal(f"load({lines})", load(lines), expected)


def test_the_newest_line_counts():
    check(["set color red", "set size 10", "set color blue", "delete size"], {"color": "blue"})


def test_a_key_comes_back():
    check(["set a 1", "delete a", "set a 2"], {"a": "2"})


def test_deleted_but_never_set():
    check(["delete a", "set b 1"], {"b": "1"})


def test_an_empty_log():
    check([], {})
