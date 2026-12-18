def test_index_of_an_element():
    v = vector_of([7, 2, 9])
    check_equal("v.index_of(7)", v.index_of(7), 0)
    check_equal("v.index_of(2)", v.index_of(2), 1)
    check_equal("v.index_of(9)", v.index_of(9), 2)


def test_index_of_the_first_of_equal_elements():
    v = vector_of([7, 2, 9, 2])
    check_equal("v.index_of(2)", v.index_of(2), 1)


def test_index_of_a_missing_value():
    v = vector_of([7, 2, 9])
    check_equal("v.index_of(5)", v.index_of(5), None)


def test_index_of_in_an_empty_vector():
    v = Vector()
    check_equal("v.index_of(7)", v.index_of(7), None)


def test_index_of_a_string():
    v = vector_of(["pear", "apple", "plum"])
    check_equal("v.index_of('apple')", v.index_of("apple"), 1)
