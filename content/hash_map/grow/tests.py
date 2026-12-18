def test_grow_doubles_the_number_of_buckets():
    m = HashMap()
    m._grow()
    check_equal("the number of buckets", len(m._buckets), 8)
    m._grow()
    check_equal("the number of buckets", len(m._buckets), 16)


def test_grow_keeps_the_entries():
    m = map_of([("ant", 5), ("cat", 7), ("cow", 3)])
    m._grow()
    check_equal("the number of buckets", len(m._buckets), 8)
    check_equal("len(m)", len(m), 3)
    check_equal("the entries", entries(m), [("ant", 5), ("cat", 7), ("cow", 3)])


def test_grow_moves_the_entries_to_their_new_buckets():
    m = map_of([("ant", 5), ("cat", 7), ("cow", 3), ("owl", 1)])
    m._grow()
    check_equal("the number of buckets", len(m._buckets), 8)
    check_buckets(m)


def test_grow_with_many_entries():
    m = map_of([(f"key {i}", i) for i in range(100)], buckets=4)
    for _ in range(5):
        m._grow()
    check_equal("the number of buckets", len(m._buckets), 128)
    check_equal("the number of entries", len(entries(m)), 100)
    check_buckets(m)
    longest = max(len(bucket) for bucket in m._buckets)
    if longest > 10:
        raise CheckFailed(f"a bucket has {longest} entries, although there are 128 buckets")
