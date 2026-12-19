def check(meetings: list[tuple[int, int]], expected: int) -> None:
    check_equal(f"rooms_needed({meetings})", rooms_needed(meetings), expected)


def test_the_example():
    check([(8, 10), (9, 12), (11, 12), (11, 14)], 3)


def test_no_meetings():
    check([], 0)


def test_one_after_the_other():
    check([(8, 9), (9, 10), (10, 12)], 1)


def test_any_order():
    check([(11, 14), (8, 10), (11, 12), (9, 12)], 3)


def test_a_long_meeting():
    check([(8, 18), (9, 10), (10, 11), (11, 12)], 2)


def test_the_busiest_moment_is_not_the_end():
    check([(1, 5), (2, 5), (3, 5), (6, 7), (8, 9)], 3)


def test_equal_meetings():
    check([(8, 10), (8, 10), (8, 10)], 3)


def test_thousands_of_meetings():
    meetings = [(start, start + 5000) for start in scrambled(10000)]
    check_fast("rooms_needed with 10000 meetings", lambda: rooms_needed(meetings))
    check_equal("the rooms for 10000 meetings", rooms_needed(meetings), 5000)
