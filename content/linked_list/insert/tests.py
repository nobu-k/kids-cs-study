def test_insert_in_the_middle():
    l = list_of([7, 2, 9])
    l.insert(2, 5)
    check_equal("the elements", elements(l), [7, 2, 5, 9])
    l.insert(1, 1)
    check_equal("the elements", elements(l), [7, 1, 2, 5, 9])


def test_insert_at_the_front():
    l = list_of([7, 2, 9])
    l.insert(0, 5)
    check_equal("the elements", elements(l), [5, 7, 2, 9])


def test_insert_at_the_end():
    l = list_of([7, 2, 9])
    l.insert(3, 5)
    check_equal("the elements", elements(l), [7, 2, 9, 5])


def test_insert_into_an_empty_list():
    l = LinkedList()
    l.insert(0, 5)
    check_equal("the elements", elements(l), [5])


def test_insert_after_the_end():
    l = list_of([7, 2, 9])
    check_raises("l.insert(4, 5)", IndexError, lambda: l.insert(4, 5))
    check_raises("l.insert(9, 5)", IndexError, lambda: l.insert(9, 5))
