def check(weights: list[int], days: int, expected: int) -> None:
    check_equal(f"smallest_truck({weights}, {days})", smallest_truck(weights, days), expected)


def test_three_days():
    check([3, 2, 2, 4, 1, 4], 3, 6)


def test_one_day():
    check([3, 2, 2, 4, 1, 4], 1, 16)


def test_more_days_than_packages():
    check([3, 2, 4], 10, 4)


def test_the_heaviest_package_decides():
    check([1, 9, 1], 2, 10)
    check([1, 9, 1], 3, 9)


def test_ten_packages():
    check([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 5, 15)


def test_one_package():
    check([7], 1, 7)


def test_many_packages():
    weights = [i * 7919 % 1000 + 1 for i in range(1000)]
    check_fast("1000 packages in 5 days", lambda: smallest_truck(weights, 5))
    capacity = smallest_truck(weights, 5)
    check_equal("the truck is fast enough", days_needed(weights, capacity) <= 5, True)
    check_equal("a smaller truck is fast enough", days_needed(weights, capacity - 1) <= 5, False)
