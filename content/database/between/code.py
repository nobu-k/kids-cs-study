def between(prices, low, high):
    """Returns the prices from `low` to `high`. The prices are sorted."""
    #: begin
    return prices[bisect_left(prices, low) : bisect_left(prices, high + 1)]
    #: end
