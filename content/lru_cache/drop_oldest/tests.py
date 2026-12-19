def test_three_entries():
    cache = cache_of(3, [("A", 1), ("C", 3), ("B", 2)])
    cache._drop_oldest()
    check_equal("the list A=1 C=3 B=2 after _drop_oldest()", describe(cache), "A=1 C=3")


def test_the_dictionary_forgets_the_key():
    cache = cache_of(3, [("A", 1), ("C", 3), ("B", 2)])
    cache._drop_oldest()
    check_equal("the keys in the dictionary", sorted(cache._entries), ["A", "C"])
    check_equal("the length", len(cache), 2)


def test_the_only_entry():
    cache = cache_of(1, [("A", 1)])
    cache._drop_oldest()
    check_equal("the list A=1 after _drop_oldest()", describe(cache), "")
    check_equal("the length", len(cache), 0)
