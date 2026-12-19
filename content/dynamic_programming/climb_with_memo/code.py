def climb_with_memo(steps: int, memo: dict[int, int]) -> int:
    """Returns in how many ways you can climb `steps` steps, taking one or two at a time.

    `memo` has the answers that are known already, with the number of steps as the key.
    """
    if steps < 2:
        return 1
    #: bug
    # TODO: use the memo. Everything else is right already.
    return climb_with_memo(steps - 1, memo) + climb_with_memo(steps - 2, memo)
    #: begin
    if steps in memo:
        return memo[steps]
    ways = climb_with_memo(steps - 1, memo) + climb_with_memo(steps - 2, memo)
    memo[steps] = ways
    return ways
    #: end
