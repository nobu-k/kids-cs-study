def fewest_coins(coins, amount):
    """Returns the fewest coins for each amount from 0 to `amount`; None if it is impossible."""
    #: begin
    fewest = [0]
    for current in range(1, amount + 1):
        fewest.append(fewest_for(coins, current, fewest))
    return fewest
    #: end
