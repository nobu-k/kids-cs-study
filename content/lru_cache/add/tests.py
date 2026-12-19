def check(capacity: int, pairs: list[tuple[str, int]], key: str, value: int, expected: str) -> None:
    cache = cache_of(capacity, pairs)
    what = f"the list {describe(cache)} with capacity {capacity} after _add({key!r}, {value})"
    cache._add(key, value)
    check_equal(what, describe(cache), expected)
    check_equal(f"{what}. The keys in the dictionary", sorted(cache._entries), sorted(expected[::4]))


def test_an_empty_cache():
    check(3, [], "A", 1, "A=1")


def test_there_is_room():
    check(3, [("A", 1), ("C", 3)], "B", 2, "B=2 A=1 C=3")


def test_the_cache_is_full():
    check(3, [("A", 1), ("C", 3), ("B", 2)], "D", 4, "D=4 A=1 C=3")


def test_a_cache_with_room_for_one_entry():
    check(1, [("A", 1)], "B", 2, "B=2")
