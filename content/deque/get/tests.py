def test_get_when_the_front_is_slot_0():
    d = deque_with([7, 2, 9, None], front=0, length=3)
    check_equal("the elements", [d.get(0), d.get(1), d.get(2)], [7, 2, 9])


def test_get_when_the_front_is_not_slot_0():
    d = deque_with([None, 7, 2, None], front=1, length=2)
    check_equal("the elements", [d.get(0), d.get(1)], [7, 2])


def test_get_when_the_elements_wrap_around():
    d = deque_with([9, None, 7, 2], front=2, length=3)
    check_equal("the elements", [d.get(0), d.get(1), d.get(2)], [7, 2, 9])


def test_get_while_the_front_moves():
    d = Deque()
    for i in range(50):
        d.push_back(2 * i)
        d.push_back(2 * i + 1)
        d.pop_front()
        check_equal("the first element", d.get(0), i + 1)
        check_equal("the last element", d.get(len(d) - 1), 2 * i + 1)
