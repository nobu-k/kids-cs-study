def fewest_coins(coins: list[int], amount: int) -> list[int | None]:
    """Returns the fewest coins for each amount from 0 to `amount`; None if it is impossible."""
    #: begin
    fewest: list[int | None] = [0]
    for current in range(1, amount + 1):
        fewest.append(fewest_for(coins, current, fewest))
    return fewest
    #: end
