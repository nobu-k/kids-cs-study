def test_reverse_an_odd_number_of_elements():
    v = vector_of([7, 5, 2, 9, 1])
    v.reverse()
    check_equal("the elements", elements(v), [1, 9, 2, 5, 7])


def test_reverse_an_even_number_of_elements():
    v = vector_of([7, 5, 2, 9])
    v.reverse()
    check_equal("the elements", elements(v), [9, 2, 5, 7])


def test_reverse_two_elements():
    v = vector_of([7, 5])
    v.reverse()
    check_equal("the elements", elements(v), [5, 7])


def test_reverse_one_element():
    v = vector_of([7])
    v.reverse()
    check_equal("the elements", elements(v), [7])


def test_reverse_an_empty_vector():
    v = Vector()
    v.reverse()
    check_equal("the elements", elements(v), [])
