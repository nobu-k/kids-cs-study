def test_swap_remove_from_the_middle():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.swap_remove(1)", v.swap_remove(1), 5)
    check_equal("the elements", elements(v), [7, 9, 2])


def test_swap_remove_the_first_element():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.swap_remove(0)", v.swap_remove(0), 7)
    check_equal("the elements", elements(v), [9, 5, 2])


def test_swap_remove_the_last_element():
    v = vector_of([7, 5, 2, 9])
    check_equal("v.swap_remove(3)", v.swap_remove(3), 9)
    check_equal("the elements", elements(v), [7, 5, 2])


def test_swap_remove_the_only_element():
    v = vector_of([7])
    check_equal("v.swap_remove(0)", v.swap_remove(0), 7)
    check_equal("len(v)", len(v), 0)


def test_swap_remove_empties_the_slot():
    v = vector_of([7, 5, 2, 9])
    v.swap_remove(1)
    check_equal("len(v)", len(v), 3)
    check_free_slots(v)
