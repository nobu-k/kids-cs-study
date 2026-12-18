def test_truncate_keeps_the_first_elements():
    v = vector_of([7, 5, 2, 9])
    v.truncate(2)
    check_equal("the elements", elements(v), [7, 5])


def test_truncate_to_zero():
    v = vector_of([7, 5, 2, 9])
    v.truncate(0)
    check_equal("len(v)", len(v), 0)


def test_truncate_to_a_larger_length():
    v = vector_of([7, 5])
    v.truncate(2)
    v.truncate(3)
    check_equal("the elements", elements(v), [7, 5])


def test_truncate_empties_the_slots():
    v = vector_of([7, 5, 2, 9])
    v.truncate(1)
    check_equal("len(v)", len(v), 1)
    check_free_slots(v)


def test_truncate_keeps_the_capacity():
    v = vector_of([7, 5, 2, 9, 1])
    v.truncate(1)
    check_equal("len(v)", len(v), 1)
    check_equal("the capacity", len(v._buffer), 8)
