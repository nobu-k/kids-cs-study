def check(times: list[int], expected: list[int]) -> None:
    check_equal(f"visits_in_last_hour({times})", visits_in_last_hour(times), expected)


def test_the_example():
    check([5, 20, 50, 64, 65, 130], [1, 2, 3, 4, 4, 1])


def test_exactly_an_hour():
    check([0, 59], [1, 2])
    check([0, 60], [1, 1])


def test_visits_at_the_same_time():
    check([10, 10, 10, 70], [1, 2, 3, 1])


def test_no_visits():
    check([], [])


def test_long_pauses():
    check([0, 100, 200, 300], [1, 1, 1, 1])


def test_a_popular_museum():
    times = [i // 200 for i in range(12000)]
    check_fast("visits_in_last_hour with 12000 visits", lambda: visits_in_last_hour(times))
    check_equal("the last one of 12000 visits", visits_in_last_hour(times)[-1], 12000)
