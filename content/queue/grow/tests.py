def test_grow_doubles_the_capacity():
    q = Queue()
    q._grow()
    check_equal("the capacity", len(q._buffer), 8)
    check_equal("len(q)", len(q), 0)


def test_grow_when_the_front_is_slot_0():
    q = queue_with([7, 2, 9, 5], front=0, length=4)
    q._grow()
    check_equal("the slots", slots(q), [7, 2, 9, 5, None, None, None, None])


def test_grow_when_the_elements_wrap_around():
    q = queue_with([9, 5, 7, 2], front=2, length=4)
    q._grow()
    check_equal("the slots", slots(q), [7, 2, 9, 5, None, None, None, None])
    check_equal("the front", q._front, 0)
    check_equal("len(q)", len(q), 4)


def test_grow_when_some_slots_are_empty():
    q = queue_with([9, None, None, 2], front=3, length=2)
    q._grow()
    check_equal("the slots", slots(q), [2, 9, None, None, None, None, None, None])


def test_enqueue_and_dequeue_after_growing():
    q = queue_with([9, 5, 7, 2], front=2, length=4)
    q.enqueue(1)
    check_equal("the dequeued elements", [q.dequeue() for _ in range(5)], [7, 2, 9, 5, 1])
