def test_peek_returns_the_first_element():
    q = queue_with([7, 2, 9, None], front=0, length=3)
    check_equal("q.peek()", q.peek(), 7)


def test_peek_when_the_front_is_not_slot_0():
    q = queue_with([5, None, 2, 9], front=2, length=3)
    check_equal("q.peek()", q.peek(), 2)


def test_peek_changes_nothing():
    q = queue_with([7, 2, 9, None], front=0, length=3)
    check_equal("the first q.peek()", q.peek(), 7)
    check_equal("the second q.peek()", q.peek(), 7)
    check_equal("len(q)", len(q), 3)
    check_equal("the slots", slots(q), [7, 2, 9, None])


def test_peek_at_an_empty_queue():
    q = Queue()
    check_raises("q.peek()", IndexError, lambda: q.peek())


def test_peek_and_dequeue_agree():
    q = Queue()
    for i in range(10):
        q.enqueue(i)
    for i in range(10):
        check_equal("q.peek()", q.peek(), i)
        check_equal("q.dequeue()", q.dequeue(), i)
