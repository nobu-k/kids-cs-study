def test_len_of_an_empty_list():
    check_equal("len(l)", len(LinkedList()), 0)


def test_len_of_one_element():
    check_equal("len(l)", len(list_of([7])), 1)


def test_len_of_many_elements():
    check_equal("len(l)", len(list_of(list(range(100)))), 100)


def test_len_does_not_change_the_list():
    l = list_of([7, 2, 9])
    check_equal("the first len(l)", len(l), 3)
    check_equal("the second len(l)", len(l), 3)
    check_equal("the elements", elements(l), [7, 2, 9])
