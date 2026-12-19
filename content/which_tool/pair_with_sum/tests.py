def check(prices: list[int], amount: int, expected: tuple[int, int] | None) -> None:
    check_equal(f"pair_with_sum({prices}, {amount})", pair_with_sum(prices, amount), expected)


def test_the_example():
    check([12, 40, 18, 25, 7, 32], 50, (18, 32))


def test_the_smaller_price_comes_first():
    check([30, 4, 10], 40, (10, 30))


def test_no_pair():
    check([10, 20, 30], 45, None)
    check([], 10, None)


def test_the_same_thing_cannot_be_bought_twice():
    check([25, 10, 3], 50, None)


def test_two_things_with_the_same_price():
    check([25, 10, 25], 50, (25, 25))


def test_prices_above_the_amount():
    check([70, 20, 90, 30], 50, (20, 30))


def test_many_prices():
    prices = [2 * price for price in scrambled(14000)]
    check_fast("pair_with_sum with 14000 prices", lambda: pair_with_sum(prices, 14001))
    check_equal("the pair in 14000 even prices for an odd amount", pair_with_sum(prices, 14001), None)
