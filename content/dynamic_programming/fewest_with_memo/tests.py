def check(coins: list[int], amount: int, expected: int | None) -> None:
    check_equal(f"fewest_with_memo({coins}, {amount}, {{0: 0}})", fewest_with_memo(coins, amount, {0: 0}), expected)


def test_the_example():
    check([1, 3, 4], 6, 2)


def test_the_order_of_the_coins_does_not_matter():
    check([4, 1, 3], 6, 2)


def test_nothing_to_pay():
    check([1, 2], 0, 0)


def test_impossible_amounts():
    check([3, 5], 4, None)
    check([3, 5], 7, None)
    check([], 2, None)


def test_the_answers_are_in_the_memo():
    memo: dict[int, int | None] = {0: 0}
    fewest_with_memo([1, 3, 4], 6, memo)
    check_equal("the memo after the amount 6", dict(sorted(memo.items())), {0: 0, 1: 1, 2: 2, 3: 1, 4: 1, 5: 2, 6: 2})


def test_an_amount_of_300():
    check_finishes(
        "cents", [20, 28, 36, 42, 300], lambda amount: fewest_with_memo([1, 5, 10, 25, 50], amount, {0: 0}), 6
    )
