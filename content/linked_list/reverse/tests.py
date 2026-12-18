def test_reverse_several_elements():
    l = list_of([7, 2, 9])
    l.reverse()
    check_equal("the elements", elements(l), [9, 2, 7])


def test_reverse_two_elements():
    l = list_of([7, 2])
    l.reverse()
    check_equal("the elements", elements(l), [2, 7])


def test_reverse_one_element():
    l = list_of([7])
    l.reverse()
    check_equal("the elements", elements(l), [7])


def test_reverse_an_empty_list():
    l = LinkedList()
    l.reverse()
    check_equal("the elements", elements(l), [])


def test_reverse_keeps_the_nodes():
    l = list_of([7, 2, 9])
    first = l._head
    l.reverse()
    check_equal("the elements", elements(l), [9, 2, 7])
    if l._head.next.next is not first:
        raise CheckFailed("the last node should be the one that was the first before")
