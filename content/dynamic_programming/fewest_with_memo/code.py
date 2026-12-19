def fewest_with_memo(coins: list[int], amount: int, memo: dict[int, int | None]) -> int | None:
    """Returns the fewest coins for `amount`, or None if it is impossible.

    `memo` has the answers that are known already. It begins with {0: 0}.
    """
    #: begin
    if amount in memo:
        return memo[amount]
    best = None
    for coin in coins:
        if coin <= amount:
            rest = fewest_with_memo(coins, amount - coin, memo)
            if rest is not None and (best is None or rest + 1 < best):
                best = rest + 1
    memo[amount] = best
    return best
    #: end
