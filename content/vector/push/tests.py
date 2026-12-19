def test_push_one_element():
    v = Vector()
    v.push(7)
    check_equal("len(v)", len(v), 1)
    check_equal("v[0]", v[0], 7)


def test_push_adds_at_the_end():
    v = Vector()
    v.push(7)
    v.push(2)
    v.push(9)
    check_equal("the elements", elements(v), [7, 2, 9])


def test_push_fills_the_buffer_before_growing():
    v = vector_of([7, 2, 9, 5])
    check_equal("the elements", elements(v), [7, 2, 9, 5])
    check_equal("the capacity", len(v._buffer), 4)


def test_push_when_all_slots_are_in_use():
    v = vector_of([7, 2, 9, 5])
    v.push(1)
    check_equal("len(v)", len(v), 5)
    check_equal("the elements", elements(v), [7, 2, 9, 5, 1])


def test_push_many_elements():
    v = vector_of(list(range(100)))
    check_equal("len(v)", len(v), 100)
    for i in range(100):
        check_equal(f"v[{i}]", v[i], i)
