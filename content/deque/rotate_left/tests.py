def test_rotate_by_one():
    d = deque_of([7, 2, 9])
    d.rotate_left(1)
    check_equal("the elements", elements(d), [2, 9, 7])


def test_rotate_by_two():
    d = deque_of([7, 2, 9, 5, 1])
    d.rotate_left(2)
    check_equal("the elements", elements(d), [9, 5, 1, 7, 2])


def test_rotate_by_the_length():
    d = deque_of([7, 2, 9])
    d.rotate_left(3)
    check_equal("len(d)", len(d), 3)
    check_equal("the elements", elements(d), [7, 2, 9])
    d.rotate_left(4)
    check_equal("the elements", elements(d), [2, 9, 7])


def test_rotate_an_empty_deque():
    d = Deque()
    d.rotate_left(2)
    check_equal("len(d)", len(d), 0)
    d.push_back(7)
    d.rotate_left(2)
    check_equal("the elements", elements(d), [7])


def test_take_turns():
    # Seven children stand in a circle. Every third one leaves.
    d = deque_of(list(range(1, 8)))
    left = []
    while len(d) > 0:
        d.rotate_left(2)
        left.append(d.pop_front())
    check_equal("the order in which they leave", left, [3, 6, 2, 7, 5, 1, 4])
