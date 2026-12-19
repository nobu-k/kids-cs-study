def check(coins: list[int], amount: int, expected: list[int] | None) -> None:
    table = fewest_coins(coins, amount)
    check_equal(f"chosen_coins({coins}, {amount}, {table})", chosen_coins(coins, amount, table), expected)


def test_the_example():
    check([1, 3, 4], 6, [3, 3])


def test_a_single_coin():
    check([1, 3, 4], 4, [4])


def test_different_coins():
    check([1, 5, 10], 17, [1, 1, 5, 10])
    check([10, 5, 1], 17, [10, 5, 1, 1])


def test_nothing_to_pay():
    check([1, 2], 0, [])


def test_an_impossible_amount():
    check([3, 5], 7, None)


def test_an_amount_below_an_impossible_one():
    check([4, 6], 14, [4, 4, 6])
