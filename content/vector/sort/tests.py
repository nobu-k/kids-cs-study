def test_sort_a_few_elements():
    v = vector_of([7, 2, 9, 1, 5])
    v.sort()
    check_equal("the elements", elements(v), [1, 2, 5, 7, 9])


def test_sort_two_elements():
    v = vector_of([7, 2])
    v.sort()
    check_equal("the elements", elements(v), [2, 7])


def test_sort_equal_elements():
    v = vector_of([3, 1, 3, 2, 1, 3])
    v.sort()
    check_equal("the elements", elements(v), [1, 1, 2, 3, 3, 3])


def test_sort_sorted_elements():
    v = vector_of([1, 2, 3, 4, 5])
    v.sort()
    check_equal("the elements", elements(v), [1, 2, 3, 4, 5])


def test_sort_an_empty_vector():
    v = Vector()
    v.sort()
    check_equal("the elements", elements(v), [])


def test_sort_strings():
    v = vector_of(["plum", "apple", "pear"])
    v.sort()
    check_equal("the elements", elements(v), ["apple", "pear", "plum"])


def test_sort_many_elements():
    # The numbers from 0 to 1008 in a mixed up order.
    v = vector_of([i * 387 % 1009 for i in range(1009)])
    v.sort()
    check_equal("len(v)", len(v), 1009)
    for i in range(1009):
        check_equal(f"v[{i}]", v[i], i)
