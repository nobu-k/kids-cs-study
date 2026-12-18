def test_enqueue_one_element():
    q = Queue()
    q.enqueue(7)
    check_equal("len(q)", len(q), 1)
    check_equal("the slots", slots(q), [7, None, None, None])


def test_enqueue_several_elements():
    q = Queue()
    q.enqueue(7)
    q.enqueue(2)
    q.enqueue(9)
    check_equal("len(q)", len(q), 3)
    check_equal("the slots", slots(q), [7, 2, 9, None])


def test_enqueue_when_the_front_is_not_slot_0():
    q = queue_with([None, 7, None, None], front=1, length=1)
    q.enqueue(2)
    check_equal("the slots", slots(q), [None, 7, 2, None])


def test_enqueue_wraps_around():
    q = queue_with([None, 7, 2, 9], front=1, length=3)
    q.enqueue(5)
    check_equal("the slots", slots(q), [5, 7, 2, 9])
    check_equal("the front", q._front, 1)


def test_enqueue_when_all_slots_are_in_use():
    q = queue_with([7, 2, 9, 5], front=0, length=4)
    q.enqueue(1)
    check_equal("len(q)", len(q), 5)
    check_equal("the slots", slots(q), [7, 2, 9, 5, 1, None, None, None])
