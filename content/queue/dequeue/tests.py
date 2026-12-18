def test_dequeue_returns_the_first_element():
    q = queue_with([7, 2, 9, None], front=0, length=3)
    check_equal("q.dequeue()", q.dequeue(), 7)
    check_equal("len(q)", len(q), 2)
    check_equal("the front", q._front, 1)


def test_dequeue_empties_the_slot():
    q = queue_with([7, 2, 9, None], front=0, length=3)
    q.dequeue()
    check_equal("the slots", slots(q), [None, 2, 9, None])


def test_dequeue_wraps_around():
    q = queue_with([5, None, 2, 9], front=2, length=3)
    check_equal("the dequeued elements", [q.dequeue(), q.dequeue(), q.dequeue()], [2, 9, 5])
    check_equal("the front", q._front, 1)
    check_equal("len(q)", len(q), 0)


def test_dequeue_from_an_empty_queue():
    q = Queue()
    check_raises("q.dequeue()", IndexError, lambda: q.dequeue())
    check_equal("len(q)", len(q), 0)


def test_elements_leave_in_the_order_they_came():
    q = Queue()
    for i in range(100):
        q.enqueue(2 * i)
        q.enqueue(2 * i + 1)
        check_equal("q.dequeue()", q.dequeue(), i)
    check_equal("len(q)", len(q), 100)
