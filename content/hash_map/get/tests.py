def test_get_an_entry():
    m = map_of([("cat", 7)])
    check_equal("m.get('cat')", m.get("cat"), 7)


def test_get_entries_in_the_same_bucket():
    m = map_of([("cat", 7), ("ant", 5), ("cow", 3)], buckets=1)
    check_equal("m.get('cat')", m.get("cat"), 7)
    check_equal("m.get('ant')", m.get("ant"), 5)
    check_equal("m.get('cow')", m.get("cow"), 3)


def test_get_an_unknown_key():
    m = map_of([("cat", 7), ("ant", 5)], buckets=1)
    check_equal("m.get('dog')", m.get("dog"), None)
    check_equal("m.get('cat')", m.get("cat"), 7)


def test_get_from_an_empty_map():
    check_equal("m.get('cat')", HashMap().get("cat"), None)


def test_get_looks_only_into_one_bucket():
    m = map_of([("cat", 7)])
    # Move the entry into a wrong bucket. Now it must not be found anymore.
    right = m._bucket_index("cat")
    m._buckets[(right + 1) % 4] = m._buckets[right]
    m._buckets[right] = []
    check_equal("m.get('cat') when it is in a wrong bucket", m.get("cat"), None)


def test_get_from_many_entries():
    m = map_of([(f"key {i}", i) for i in range(100)], buckets=128)
    for i in range(100):
        check_equal(f"m.get('key {i}')", m.get(f"key {i}"), i)
