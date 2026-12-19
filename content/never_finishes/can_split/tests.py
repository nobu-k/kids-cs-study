def check(values: list[int], expected: bool) -> None:
    check_equal(f"can_split({values})", can_split(values), expected)


def test_two_and_two():
    check([2, 3, 7, 8], True)


def test_one_against_all():
    check([9, 2, 3, 4], True)


def test_odd_total():
    check([2, 3, 4], False)


def test_not_possible():
    check([2, 2, 5, 5, 8], False)


def test_no_coins():
    check([], True)


def test_one_coin():
    check([4], False)


def collection(coins: int) -> bool:
    """All values are even, but half of the total is odd. So it is not possible."""
    values = [2 * (i * 7 % 19 + 1) for i in range(coins)]
    if sum(values) % 4 == 0:
        values[0] += 2
    return can_split(values)


def test_60_coins():
    check_finishes("coins", [12, 14, 16, 18, 60], collection, False)
