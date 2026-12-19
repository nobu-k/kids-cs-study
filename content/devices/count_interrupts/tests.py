def check(times: list[int], wait: int, expected: int) -> None:
    check_equal(f"count_interrupts({times}, {wait})", count_interrupts(times, wait), expected)


def test_the_example():
    check([3, 5, 9, 14, 16, 40], 10, 3)


def test_exactly_at_the_end():
    check([0, 10], 10, 2)


def test_all_at_once():
    check([5, 5, 5, 5], 1, 1)


def test_without_waiting_together():
    check([1, 2, 3, 4], 1, 4)


def test_no_packets():
    check([], 10, 0)
