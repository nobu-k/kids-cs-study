def check(weights: list[int], count: int, expected: list[int]) -> None:
    check_equal(f"fair_turns({weights}, {count})", fair_turns(weights, count), expected)


def test_twice_as_much():
    check([1, 2], 6, [0, 1, 1, 0, 1, 1])


def test_equal_weights():
    check([1, 1, 1], 6, [0, 1, 2, 0, 1, 2])


def test_three_weights():
    check([1, 2, 3], 12, [0, 1, 2, 2, 1, 2, 0, 1, 2, 2, 1, 2])


def test_only_one_task():
    check([4], 3, [0, 0, 0])
