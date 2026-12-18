def test_pop_front_returns_the_first_element():
    l = list_of([7, 2, 9])
    check_equal("l.pop_front()", l.pop_front(), 7)
    check_equal("the elements", elements(l), [2, 9])


def test_pop_front_until_the_list_is_empty():
    l = list_of([7, 2])
    check_equal("the first l.pop_front()", l.pop_front(), 7)
    check_equal("the second l.pop_front()", l.pop_front(), 2)
    check_equal("the elements", elements(l), [])


def test_pop_front_from_an_empty_list():
    l = LinkedList()
    check_raises("l.pop_front()", IndexError, lambda: l.pop_front())
