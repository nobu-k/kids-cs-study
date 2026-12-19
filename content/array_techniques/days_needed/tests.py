def check(weights: list[int], capacity: int, expected: int) -> None:
    check_equal(f"days_needed({weights}, {capacity})", days_needed(weights, capacity), expected)


def test_three_days():
    check([3, 2, 2, 4, 1, 4], 6, 3)


def test_a_smaller_truck():
    check([3, 2, 2, 4, 1, 4], 5, 4)


def test_everything_fits():
    check([3, 2, 2], 100, 1)


def test_exactly_full():
    check([4, 4, 4], 8, 2)


def test_one_package_per_day():
    check([5, 5, 5], 5, 3)


def test_the_order_stays():
    # 1 and 3 would fit together, but there is a 4 in between.
    check([3, 4, 1], 4, 3)


def test_no_packages():
    check([], 5, 0)
