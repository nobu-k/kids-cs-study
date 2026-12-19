def check(times: list[int], quiet: int, expected: list[int]) -> None:
    check_equal(f"key_presses({times}, {quiet})", key_presses(times, quiet), expected)


def test_two_presses():
    check([100, 102, 103, 107, 250, 251], 20, [100, 250])


def test_exactly_long_enough():
    check([0, 20, 40], 20, [0, 20, 40])


def test_a_long_row_of_signals():
    check([0, 8, 16, 24, 32], 20, [0, 24])


def test_no_signals():
    check([], 20, [])
