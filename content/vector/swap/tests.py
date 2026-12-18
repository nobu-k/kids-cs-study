def test_swap_two_elements():
    v = vector_of([7, 5, 2, 9])
    v.swap(0, 2)
    check_equal("the elements", elements(v), [2, 5, 7, 9])


def test_swap_in_the_other_direction():
    v = vector_of([7, 5, 2, 9])
    v.swap(3, 1)
    check_equal("the elements", elements(v), [7, 9, 2, 5])


def test_swap_twice_restores_the_order():
    v = vector_of([7, 5, 2, 9])
    v.swap(0, 3)
    check_equal("after one swap", elements(v), [9, 5, 2, 7])
    v.swap(0, 3)
    check_equal("after two swaps", elements(v), [7, 5, 2, 9])


def test_swap_an_element_with_itself():
    v = vector_of([7, 5, 2, 9])
    v.swap(1, 1)
    check_equal("the elements", elements(v), [7, 5, 2, 9])


def test_swap_after_the_end():
    v = vector_of([7, 5])
    check_raises("v.swap(0, 2)", IndexError, lambda: v.swap(0, 2))
