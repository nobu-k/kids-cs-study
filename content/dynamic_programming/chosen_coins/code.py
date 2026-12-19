def chosen_coins(coins, amount, fewest):
    """Returns the fewest coins for `amount`, using the table from fewest_coins."""
    #: begin
    if fewest[amount] is None:
        return None
    result = []
    while amount > 0:
        for coin in coins:
            if coin <= amount and fewest[amount - coin] == fewest[amount] - 1:
                result.append(coin)
                amount -= coin
                break
    return result
    #: end
