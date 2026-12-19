def check(priorities: list[int], waits_for: list[int | None], expected: list[int]) -> None:
    check_equal(f"inherit({priorities}, {waits_for})", inherit(priorities, waits_for), expected)


def test_on_mars():
    check([9, 5, 1], [2, None, None], [9, 5, 9])


def test_nobody_waits():
    check([3, 1, 2], [None, None, None], [3, 1, 2])


def test_a_chain():
    check([1, 2, 3, 9], [None, 0, 1, 2], [9, 9, 9, 9])


def test_two_are_waiting():
    check([1, 4, 6], [None, 0, 0], [6, 4, 6])


def test_the_holder_is_more_important_already():
    check([8, 2], [None, 0], [8, 2])
