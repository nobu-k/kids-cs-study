def check(payments: list[int], expected: int) -> None:
    check_equal(f"best_shifts({payments})", best_shifts(payments), expected)


def test_the_example():
    check([20, 50, 40, 10, 60], 120)


def test_one_day():
    check([70], 70)


def test_no_days():
    check([], 0)


def test_two_days():
    check([30, 80], 80)


def test_every_second_day_is_not_the_best():
    check([60, 10, 20, 70], 130)


def test_the_best_day_is_not_in_the_best_plan():
    check([50, 60, 50], 100)


def test_several_days_off():
    check([90, 10, 10, 10, 90, 20], 190)


def test_many_days():
    payments = [10 + day * 7 % 13 for day in range(35)]
    check_fast("best_shifts with 35 days", lambda: best_shifts(payments))
    check_equal(f"best_shifts({payments})", best_shifts(payments), 308)
