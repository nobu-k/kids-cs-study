FIRST = [("lock", 0), ("lock", 1), ("unlock", 1), ("unlock", 0)]
SECOND = [("lock", 1), ("lock", 0), ("unlock", 0), ("unlock", 1)]


def check(programs: list[list[Step]], order: list[int], expected: bool) -> None:
    check_equal(f"has_deadlock({programs}, {order})", has_deadlock(programs, order), expected)


def test_taking_turns():
    check([FIRST, SECOND], [0, 1], True)


def test_a_lucky_order():
    check([FIRST, SECOND], [0, 0, 0, 0, 1], False)


def test_the_same_order_of_locks():
    check([FIRST, FIRST], [0, 1], False)
    check([FIRST, FIRST], [1, 0, 1], False)


def test_a_single_thread():
    check([FIRST, []], [0, 1], False)
