def add(cache: Cache, key: str, value: int) -> None:
    entry = Entry(key, value)
    cache._entries[key] = entry
    cache._link_first(entry)


def test_an_empty_list():
    cache = Cache(5)
    add(cache, "A", 1)
    check_equal("the list after adding A=1", describe(cache), "A=1")


def test_other_entries():
    cache = cache_of(5, [("C", 3), ("A", 1)])
    add(cache, "B", 2)
    check_equal("the list C=3 A=1 after adding B=2", describe(cache), "B=2 C=3 A=1")


def test_several_entries():
    cache = Cache(5)
    for key, value in [("A", 1), ("B", 2), ("C", 3)]:
        add(cache, key, value)
    check_equal("the list after adding A=1, B=2 and C=3", describe(cache), "C=3 B=2 A=1")


def test_moving_an_entry():
    cache = cache_of(5, [("C", 3), ("A", 1), ("B", 2)])
    entry = cache._entries["B"]
    cache._unlink(entry)
    cache._link_first(entry)
    check_equal("the list C=3 A=1 B=2 after moving B", describe(cache), "B=2 C=3 A=1")
