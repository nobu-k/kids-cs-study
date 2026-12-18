def test_sort_a_few_elements():
    v = vector_of([7, 2, 9, 5])
    v.insertion_sort()
    check_equal("the elements", elements(v), [2, 5, 7, 9])


def test_sort_elements_in_reverse_order():
    v = vector_of([5, 4, 3, 2, 1])
    v.insertion_sort()
    check_equal("the elements", elements(v), [1, 2, 3, 4, 5])


def test_sort_equal_elements():
    v = vector_of([3, 1, 3, 2, 1])
    v.insertion_sort()
    check_equal("the elements", elements(v), [1, 1, 2, 3, 3])


def test_sort_sorted_elements():
    v = vector_of([1, 2, 3])
    v.insertion_sort()
    check_equal("the elements", elements(v), [1, 2, 3])


def test_sort_an_empty_vector():
    v = Vector()
    v.insertion_sort()
    check_equal("the elements", elements(v), [])


def test_sort_strings():
    v = vector_of(["plum", "apple", "pear"])
    v.insertion_sort()
    check_equal("the elements", elements(v), ["apple", "pear", "plum"])
