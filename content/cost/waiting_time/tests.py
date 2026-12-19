def check(seconds_for_1000: float, seconds_for_2000: float, photos: int, expected: float) -> None:
    actual = waiting_time(seconds_for_1000, seconds_for_2000, photos)
    check_equal(f"waiting_time({seconds_for_1000}, {seconds_for_2000}, {photos})", actual, expected)


def test_the_two_measured_times():
    check(1, 4, 1000, 1)
    check(1, 4, 2000, 4)


def test_the_next_photos_take_4_times_as_long():
    check(1, 4, 4000, 16)
    check(1, 4, 8000, 64)


def test_the_64000_photos_take_more_than_an_hour():
    check(1, 4, 64000, 4096)


def test_a_program_that_takes_2_times_as_long():
    check(1, 2, 4000, 4)
    check(3, 6, 8000, 24)
    check(1, 2, 64000, 64)


def test_a_program_that_always_takes_the_same_time():
    check(5, 5, 64000, 5)


def test_a_fast_computer():
    check(0.5, 2, 4000, 8)
    check(0.25, 0.5, 8000, 2)


def test_a_million_photos_take_12_days():
    check(1, 4, 1024000, 1048576)


def test_with_a_better_program_they_take_17_minutes():
    check(1, 2, 1024000, 1024)
