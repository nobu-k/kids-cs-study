def fewest_for(coins: list[int], amount: int, fewest: list[int | None]) -> int | None:
    """Returns the fewest coins for `amount`, or None if it is impossible.

    `fewest` has the answers for all smaller amounts, beginning with 0.
    """
    #: begin
    best = None
    for coin in coins:
        if coin <= amount and fewest[amount - coin] is not None:
            count = fewest[amount - coin] + 1
            if best is None or count < best:
                best = count
    return best
    #: end
