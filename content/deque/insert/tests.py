def test_insert_near_the_front():
    d = deque_with([7, 2, 9, 5, 1, None, None, None], front=0, length=5)
    d.insert(1, 4)
    check_equal("the elements", elements(d), [7, 4, 2, 9, 5, 1])
    check_equal("the slots", slots(d), [4, 2, 9, 5, 1, None, None, 7])


def test_insert_near_the_back():
    d = deque_with([7, 2, 9, 5, 1, None, None, None], front=0, length=5)
    d.insert(4, 4)
    check_equal("the elements", elements(d), [7, 2, 9, 5, 4, 1])
    check_equal("the slots", slots(d), [7, 2, 9, 5, 4, 1, None, None])


def test_insert_at_both_ends():
    d = deque_of([7, 2, 9])
    d.insert(0, 5)
    d.insert(4, 1)
    check_equal("the elements", elements(d), [5, 7, 2, 9, 1])


def test_insert_into_an_empty_deque():
    d = Deque()
    d.insert(0, 7)
    check_equal("the elements", elements(d), [7])


def test_insert_at_every_position():
    for position in range(9):
        d = deque_with([4, 5, 6, 7, 0, 1, 2, 3], front=4, length=8)
        d.insert(position, 9)
        expected = list(range(8))
        expected.insert(position, 9)
        check_equal(f"the elements after d.insert({position}, 9)", elements(d), expected)


def test_insert_after_the_end():
    d = deque_of([7, 2, 9])
    check_raises("d.insert(4, 5)", IndexError, lambda: d.insert(4, 5))
