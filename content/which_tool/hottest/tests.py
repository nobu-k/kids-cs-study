def check(temperatures: list[int], days: int, expected: list[int]) -> None:
    check_equal(f"hottest({temperatures}, {days})", hottest(temperatures, days), expected)


def test_the_example():
    check([21, 25, 19, 18, 22, 20, 17], 3, [25, 25, 22, 22, 22])


def test_periods_of_one_day():
    check([3, 1, 2], 1, [3, 1, 2])


def test_one_period():
    check([3, 1, 4, 1], 4, [4])


def test_it_gets_hotter():
    check([1, 2, 3, 4], 2, [2, 3, 4])


def test_it_gets_colder():
    check([4, 3, 2, 1], 2, [4, 3, 2])


def test_equal_temperatures():
    check([5, 5, 1, 5, 5], 2, [5, 5, 5, 5])


def test_below_zero():
    check([-3, -5, -8, -1], 2, [-3, -5, -1])


def test_periods_of_many_years():
    temperatures = scrambled(50000)
    check_fast("hottest with 50000 days and periods of 10000 days", lambda: hottest(temperatures, 10000))
    check_equal("the lowest one of the results", min(hottest(temperatures, 10000)), 49989)
