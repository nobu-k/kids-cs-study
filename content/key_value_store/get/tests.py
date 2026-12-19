def check(tables: list[dict[str, str | None]], key: str, expected: str | None) -> None:
    check_equal(f"get({tables}, {key!r})", get(tables, key), expected)


def test_the_newest_value():
    check([{"color": "blue"}, {"size": None}, {"color": "red", "size": "10"}], "color", "blue")


def test_a_tombstone():
    check([{"color": "blue"}, {"size": None}, {"color": "red", "size": "10"}], "size", None)


def test_only_in_the_oldest_table():
    check([{"a": "1"}, {"b": "2"}, {"c": "3"}], "c", "3")


def test_unknown():
    check([{"a": "1"}], "x", None)


def test_created_again_after_deleting():
    check([{"a": "2"}, {"a": None}, {"a": "1"}], "a", "2")
