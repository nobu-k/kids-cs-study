def check(pairs: list[tuple[str, int]], key: str, expected: str) -> None:
    cache = cache_of(5, pairs)
    cache._unlink(cache._entries[key])
    check_equal(f"the list {describe(cache_of(5, pairs))} after taking out {key}", describe(cache), expected)


def test_an_entry_in_the_middle():
    check([("C", 3), ("A", 1), ("B", 2)], "A", "C=3 B=2")


def test_the_first_entry():
    check([("C", 3), ("A", 1), ("B", 2)], "C", "A=1 B=2")


def test_the_last_entry():
    check([("C", 3), ("A", 1), ("B", 2)], "B", "C=3 A=1")


def test_the_only_entry():
    check([("A", 1)], "A", "")
