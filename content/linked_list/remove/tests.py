def test_remove_in_the_middle():
    l = list_of([7, 2, 9, 5])
    check_equal("l.remove(2)", l.remove(2), 9)
    check_equal("the elements", elements(l), [7, 2, 5])
    check_equal("l.remove(1)", l.remove(1), 2)
    check_equal("the elements", elements(l), [7, 5])


def test_remove_the_first_element():
    l = list_of([7, 2, 9])
    check_equal("l.remove(0)", l.remove(0), 7)
    check_equal("the elements", elements(l), [2, 9])


def test_remove_the_last_element():
    l = list_of([7, 2, 9])
    check_equal("l.remove(2)", l.remove(2), 9)
    check_equal("the elements", elements(l), [7, 2])


def test_remove_the_only_element():
    l = list_of([7])
    check_equal("l.remove(0)", l.remove(0), 7)
    check_equal("the elements", elements(l), [])


def test_remove_after_the_end():
    l = list_of([7, 2, 9])
    check_raises("l.remove(3)", IndexError, lambda: l.remove(3))
    check_raises("l.remove(9)", IndexError, lambda: l.remove(9))
    check_equal("the elements", elements(l), [7, 2, 9])


def test_remove_from_an_empty_list():
    l = LinkedList()
    check_raises("l.remove(0)", IndexError, lambda: l.remove(0))
