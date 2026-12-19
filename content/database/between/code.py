def between(prices: list[int], low: int, high: int) -> list[int]:
    """Returns the prices from `low` to `high`. The prices are sorted."""
    #: begin
    return prices[bisect_left(prices, low) : bisect_left(prices, high + 1)]
    #: end
