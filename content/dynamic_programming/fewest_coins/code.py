def fewest_coins(coins, amount):
    """Returns the fewest coins for each amount from 0 to `amount`; None if it is impossible."""
    #: begin
    fewest = [0]
    for current in range(1, amount + 1):
        best = None
        for coin in coins:
            if coin <= current and fewest[current - coin] is not None:
                count = fewest[current - coin] + 1
                if best is None or count < best:
                    best = count
        fewest.append(best)
    return fewest
    #: end
