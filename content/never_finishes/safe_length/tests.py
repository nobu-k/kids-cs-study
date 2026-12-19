def check(symbols: int, guesses_per_second: int, years: int, expected: int) -> None:
    what = f"safe_length({symbols}, {guesses_per_second}, {years})"
    check_equal(what, safe_length(symbols, guesses_per_second, years), expected)


def test_by_hand():
    # One guess per second makes 31,536,000 guesses per year.
    check(10, 1, 1, 8)


def test_one_symbol_is_enough():
    check(40000000, 1, 1, 1)


def test_small_letters():
    check(26, 100000000000, 100, 15)


def test_all_symbols():
    check(95, 100000000000, 100, 11)


def test_only_zeros_and_ones():
    check(2, 100000000000, 100, 69)


def test_a_faster_attacker():
    # 1,000 times as fast, but two or three letters more are enough.
    check(26, 100000000000000, 100, 17)


def test_exactly_enough():
    check(31536000, 1, 1, 1)
    check(31536000, 31536000, 1, 2)
