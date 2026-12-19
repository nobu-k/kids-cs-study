def check(layers: list[dict[str, str | None]], expected: list[str]) -> None:
    check_equal(f"list_files({layers})", list_files(layers), expected)


def test_the_example():
    check([{"b": "2", "d": "1"}, {"b": None}, {"a": "1", "b": "1", "c": "1"}], ["a", "b", "c", "d"])


def test_everything_is_deleted():
    check([{"a": None}, {"a": "1"}], [])


def test_deleted_but_never_there():
    check([{"x": None}, {"a": "1"}], ["a"])


def test_no_layers():
    check([], [])
