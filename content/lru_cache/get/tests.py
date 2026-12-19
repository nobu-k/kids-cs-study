def check(key: str, expected_value: int | None, expected_list: str) -> None:
    cache = cache_of(5, [("C", 3), ("A", 1), ("B", 2)])
    check_equal(f"get({key!r}) with the list C=3 A=1 B=2", cache.get(key), expected_value)
    check_equal(f"the list after get({key!r})", describe(cache), expected_list)


def test_an_entry_in_the_middle():
    check("A", 1, "A=1 C=3 B=2")


def test_the_last_entry():
    check("B", 2, "B=2 C=3 A=1")


def test_the_first_entry():
    check("C", 3, "C=3 A=1 B=2")


def test_an_unknown_key():
    check("X", None, "C=3 A=1 B=2")


def test_an_empty_cache():
    check_equal("get('A') without entries", Cache(2).get("A"), None)
