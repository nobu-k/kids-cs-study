def test_remove_an_entry():
    m = map_of([("cat", 7), ("ant", 5), ("cow", 3)])
    check_equal("m.remove('ant')", m.remove("ant"), 5)
    check_equal("len(m)", len(m), 2)
    check_equal("the entries", entries(m), [("cat", 7), ("cow", 3)])


def test_remove_entries_from_the_same_bucket():
    m = map_of([("cat", 7), ("ant", 5), ("dog", 1)], buckets=1)
    check_equal("m.remove('ant')", m.remove("ant"), 5)
    check_equal("the entries", entries(m), [("cat", 7), ("dog", 1)])
    check_equal("m.remove('dog')", m.remove("dog"), 1)
    check_equal("the entries", entries(m), [("cat", 7)])
    check_equal("m.remove('cat')", m.remove("cat"), 7)
    check_equal("the entries", entries(m), [])


def test_remove_an_unknown_key():
    m = map_of([("cat", 7), ("ant", 5)], buckets=1)
    check_equal("m.remove('dog')", m.remove("dog"), None)
    check_equal("len(m)", len(m), 2)
    check_equal("the entries", entries(m), [("ant", 5), ("cat", 7)])


def test_remove_a_key_twice():
    m = map_of([("cat", 7)])
    check_equal("the first m.remove('cat')", m.remove("cat"), 7)
    check_equal("the second m.remove('cat')", m.remove("cat"), None)
    check_equal("len(m)", len(m), 0)
