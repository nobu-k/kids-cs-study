def test_remove_from_the_middle():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.remove(1)", v.remove(1), 5)
    check_equal("the elements", elements(v), [7, 2, 9])


def test_remove_the_first_element():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.remove(0)", v.remove(0), 7)
    check_equal("the elements", elements(v), [5, 2, 9])


def test_remove_the_last_element():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.remove(3)", v.remove(3), 9)
    check_equal("the elements", elements(v), [7, 5, 2])


def test_remove_the_only_element():
    v = vector_of([7])
    check_equal("v.remove(0)", v.remove(0), 7)
    check_equal("len(v)", len(v), 0)


def test_remove_empties_the_slot():
    v = vector_of([7, 5, 2, 9])
    v.remove(1)
    check_equal("len(v)", len(v), 3)
    check_free_slots(v)


def test_remove_after_the_end():
    v = vector_of([7, 5])
    check_raises("v.remove(2)", IndexError, lambda: v.remove(2))
