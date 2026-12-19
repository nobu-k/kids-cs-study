def pair_with_sum(prices: list[int], amount: int) -> tuple[int, int] | None:
    """Returns two of the prices that add up to `amount`, the smaller one first, or None."""
    #: begin
    seen = set()
    for price in prices:
        other = amount - price
        if other in seen:
            return min(price, other), max(price, other)
        seen.add(price)
    return None
    #: end
