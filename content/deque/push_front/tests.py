def test_push_front_before_slot_2():
    d = deque_with([None, None, 7, 2], front=2, length=2)
    d.push_front(9)
    check_equal("len(d)", len(d), 3)
    check_equal("the front", d._front, 1)
    check_equal("the slots", slots(d), [None, 9, 7, 2])


def test_push_front_before_slot_0():
    d = deque_with([7, 2, None, None], front=0, length=2)
    d.push_front(5)
    check_equal("the front", d._front, 3)
    check_equal("the slots", slots(d), [7, 2, None, 5])


def test_push_front_on_an_empty_deque():
    d = Deque()
    d.push_front(7)
    check_equal("len(d)", len(d), 1)
    check_equal("the elements", elements(d), [7])


def test_push_front_when_all_slots_are_in_use():
    d = deque_with([9, 5, 7, 2], front=2, length=4)
    d.push_front(1)
    check_equal("len(d)", len(d), 5)
    check_equal("the elements", elements(d), [1, 7, 2, 9, 5])


def test_push_at_both_ends():
    d = Deque()
    for i in range(1, 10):
        d.push_front(-i)
        d.push_back(i)
    expected = [i for i in range(-9, 10) if i != 0]
    check_equal("the elements", elements(d), expected)
