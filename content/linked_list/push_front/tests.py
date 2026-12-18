def test_push_front_on_an_empty_list():
    l = LinkedList()
    l.push_front(7)
    check_equal("the elements", elements(l), [7])


def test_push_front_several_times():
    l = LinkedList()
    l.push_front(9)
    l.push_front(2)
    l.push_front(7)
    check_equal("the elements", elements(l), [7, 2, 9])


def test_push_front_keeps_the_other_nodes():
    l = list_of([7, 2])
    old_head = l._head
    l.push_front(5)
    check_equal("the elements", elements(l), [5, 7, 2])
    if l._head.next is not old_head:
        raise CheckFailed("the old head should be the node after the new one")
