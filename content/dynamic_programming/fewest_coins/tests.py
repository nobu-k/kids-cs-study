def check(coins: list[int], amount: int, expected: list[int | None]) -> None:
    check_equal(f"fewest_coins({coins}, {amount})", fewest_coins(coins, amount), expected)


def test_the_example():
    check([1, 3, 4], 6, [0, 1, 2, 1, 1, 2, 2])


def test_the_order_of_the_coins_does_not_matter():
    check([4, 1, 3], 6, [0, 1, 2, 1, 1, 2, 2])


def test_impossible_amounts():
    check([3, 5], 8, [0, None, None, 1, None, 1, 2, None, 2])


def test_nothing_to_pay():
    check([1, 2], 0, [0])


def test_no_coins():
    check([], 2, [0, None, None])


def test_a_large_amount():
    table = fewest_coins([1, 5, 10, 25, 50], 1999)
    check_equal("the fewest of the coins 1, 5, 10, 25, 50 for 1999", table[1999], 46)
