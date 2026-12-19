def check(requests: list[int], head: int, expected: list[int]) -> None:
    check_equal(f"serve_order({requests}, {head})", serve_order(requests, head), expected)


def test_the_example():
    check([95, 10, 60, 20], 50, [60, 95, 20, 10])


def test_nothing_above():
    check([10, 30, 20], 50, [30, 20, 10])


def test_exactly_at_the_head():
    check([70, 50, 20], 50, [50, 70, 20])


def test_the_same_track_twice():
    check([60, 10, 60], 50, [60, 60, 10])


def test_no_requests():
    check([], 50, [])
