def test_push_back_on_an_empty_list():
    l = LinkedList()
    l.push_back(7)
    check_equal("the elements", elements(l), [7])


def test_push_back_after_one_element():
    l = list_of([7])
    l.push_back(2)
    check_equal("the elements", elements(l), [7, 2])


def test_push_back_after_several_elements():
    l = list_of([7, 2, 9])
    l.push_back(5)
    l.push_back(1)
    check_equal("the elements", elements(l), [7, 2, 9, 5, 1])
