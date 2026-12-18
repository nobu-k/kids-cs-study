def test_pop_back_returns_the_last_element():
    d = deque_with([None, 7, 2, None], front=1, length=2)
    check_equal("d.pop_back()", d.pop_back(), 2)
    check_equal("len(d)", len(d), 1)
    check_equal("the front", d._front, 1)


def test_pop_back_empties_the_slot():
    d = deque_with([None, 7, 2, None], front=1, length=2)
    d.pop_back()
    check_equal("the slots", slots(d), [None, 7, None, None])


def test_pop_back_when_the_elements_wrap_around():
    d = deque_with([9, None, 7, 2], front=2, length=3)
    check_equal("the removed elements", [d.pop_back(), d.pop_back(), d.pop_back()], [9, 2, 7])
    check_equal("len(d)", len(d), 0)


def test_pop_back_from_an_empty_deque():
    d = Deque()
    check_raises("d.pop_back()", IndexError, lambda: d.pop_back())
    check_equal("len(d)", len(d), 0)


def test_use_the_deque_as_a_stack():
    d = Deque()
    for i in range(20):
        d.push_back(i)
    for i in reversed(range(20)):
        check_equal("d.pop_back()", d.pop_back(), i)
