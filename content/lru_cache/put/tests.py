def check(capacity: int, pairs: list[tuple[str, int]], key: str, value: int, expected: str) -> None:
    cache = cache_of(capacity, pairs)
    what = f"the list {describe(cache)} with capacity {capacity} after put({key!r}, {value})"
    cache.put(key, value)
    check_equal(what, describe(cache), expected)
    check_equal(f"{what}. The length", len(cache), len(expected.split()))


def test_an_empty_cache():
    check(3, [], "A", 1, "A=1")


def test_a_new_key():
    check(3, [("A", 1), ("C", 3)], "B", 2, "B=2 A=1 C=3")


def test_a_new_key_in_a_full_cache():
    check(3, [("A", 1), ("C", 3), ("B", 2)], "D", 4, "D=4 A=1 C=3")


def test_a_known_key():
    check(3, [("A", 1), ("C", 3), ("B", 2)], "C", 7, "C=7 A=1 B=2")


def test_a_known_key_in_a_cache_with_one_entry():
    check(1, [("A", 1)], "A", 5, "A=5")
    check(1, [("A", 1)], "B", 2, "B=2")


def test_get_protects_an_entry():
    cache = Cache(2)
    cache.put("A", 1)
    cache.put("B", 2)
    cache.get("A")
    cache.put("C", 3)
    check_equal("A, which was used after B", cache.get("A"), 1)
    check_equal("B, which was used least recently", cache.get("B"), None)


def test_many_entries():
    cache = Cache(10)
    for number in range(1000):
        cache.put(str(number % 37), number)
    expected = " ".join(f"{number % 37}={number}" for number in range(999, 989, -1))
    check_equal("the list after 1000 calls of put", describe(cache), expected)
