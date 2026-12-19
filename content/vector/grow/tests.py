def test_grow_doubles_the_capacity():
    v = Vector()
    v._grow()
    check_equal("the capacity", len(v._buffer), 8)
    v._grow()
    check_equal("the capacity", len(v._buffer), 16)


def test_grow_keeps_the_elements():
    v = vector_of([7, 2, 9, 5])
    v._grow()
    check_equal("len(v)", len(v), 4)
    check_equal("the elements", elements(v), [7, 2, 9, 5])
    check_free_slots(v)


def test_grow_when_some_slots_are_empty():
    v = vector_of([7, 2])
    v._grow()
    check_equal("the capacity", len(v._buffer), 8)
    check_equal("the elements", elements(v), [7, 2])


def test_push_grows_the_vector():
    v = vector_of(list(range(1000)))
    check_equal("len(v)", len(v), 1000)
    for i in range(1000):
        check_equal(f"v[{i}]", v[i], i)
    check_equal("the capacity", len(v._buffer), 1024)
