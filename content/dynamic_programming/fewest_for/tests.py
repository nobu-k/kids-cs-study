def check(coins: list[int], amount: int, fewest: list[int | None], expected: int | None) -> None:
    check_equal(f"fewest_for({coins}, {amount}, {fewest})", fewest_for(coins, amount, fewest), expected)


def test_the_example():
    check([1, 3, 4], 6, [0, 1, 2, 1, 1, 2], 2)


def test_a_single_coin_is_enough():
    check([1, 3, 4], 3, [0, 1, 2], 1)


def test_the_order_of_the_coins_does_not_matter():
    check([4, 1, 3], 6, [0, 1, 2, 1, 1, 2], 2)


def test_all_coins_are_too_large():
    check([3, 5], 2, [0, None], None)


def test_the_rest_is_impossible():
    check([3, 5], 4, [0, None, None, 1], None)
    check([3, 5], 8, [0, None, None, 1, None, 1, 2, None], 2)
