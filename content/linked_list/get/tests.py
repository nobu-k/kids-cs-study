def test_get_the_first_element():
    l = list_of([7, 2, 9])
    check_equal("l.get(0)", l.get(0), 7)


def test_get_the_other_elements():
    l = list_of([7, 2, 9])
    check_equal("l.get(1)", l.get(1), 2)
    check_equal("l.get(2)", l.get(2), 9)


def test_get_after_the_end():
    l = list_of([7, 2, 9])
    check_raises("l.get(3)", IndexError, lambda: l.get(3))
    check_raises("l.get(10)", IndexError, lambda: l.get(10))


def test_get_from_an_empty_list():
    l = LinkedList()
    check_raises("l.get(0)", IndexError, lambda: l.get(0))
