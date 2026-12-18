def test_insert_in_the_middle():
    v = vector_of([7, 2, 9])
    v.insert(1, 5)
    check_equal("len(v)", len(v), 4)
    check_equal("the elements", elements(v), [7, 5, 2, 9])


def test_insert_at_the_front():
    v = vector_of([7, 2, 9])
    v.insert(0, 5)
    check_equal("the elements", elements(v), [5, 7, 2, 9])


def test_insert_at_the_end():
    v = vector_of([7, 2, 9])
    v.insert(3, 5)
    check_equal("the elements", elements(v), [7, 2, 9, 5])


def test_insert_into_an_empty_vector():
    v = Vector()
    v.insert(0, 5)
    check_equal("the elements", elements(v), [5])


def test_insert_when_all_slots_are_in_use():
    v = vector_of([7, 2, 9, 5])
    v.insert(2, 1)
    check_equal("the elements", elements(v), [7, 2, 1, 9, 5])


def test_insert_after_the_end():
    v = vector_of([7, 2, 9])
    check_raises("v.insert(4, 5)", IndexError, lambda: v.insert(4, 5))
