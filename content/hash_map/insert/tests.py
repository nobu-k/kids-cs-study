def test_insert_one_entry():
    m = HashMap()
    m.insert("cat", 7)
    check_equal("len(m)", len(m), 1)
    check_equal("the entries", entries(m), [("cat", 7)])
    check_buckets(m)


def test_insert_several_entries():
    m = HashMap()
    m.insert("cat", 7)
    m.insert("ant", 5)
    m.insert("cow", 3)
    check_equal("len(m)", len(m), 3)
    check_equal("the entries", entries(m), [("ant", 5), ("cat", 7), ("cow", 3)])
    check_buckets(m)


def test_insert_replaces_the_value():
    m = HashMap()
    m.insert("cat", 7)
    m.insert("ant", 5)
    m.insert("cat", 8)
    check_equal("len(m)", len(m), 2)
    check_equal("the entries", entries(m), [("ant", 5), ("cat", 8)])


def test_replacing_does_not_grow_the_map():
    m = map_of([("ant", 1), ("cat", 2), ("cow", 3), ("owl", 4)])
    m.insert("owl", 5)
    check_equal("the number of buckets", len(m._buckets), 4)
    check_equal("len(m)", len(m), 4)


def test_insert_when_there_are_as_many_entries_as_buckets():
    m = map_of([("ant", 1), ("cat", 2), ("cow", 3), ("owl", 4)])
    m.insert("pig", 5)
    check_equal("the number of buckets", len(m._buckets), 8)
    check_equal("len(m)", len(m), 5)
    check_buckets(m)


def test_insert_many_entries():
    m = HashMap()
    for i in range(100):
        m.insert(f"key {i}", i)
    check_equal("len(m)", len(m), 100)
    check_equal("the number of buckets", len(m._buckets), 128)
    check_buckets(m)
