def smallest_truck(weights: list[int], days: int) -> int:
    """Returns the smallest capacity that delivers all packages within `days` days."""
    #: begin
    low = max(weights)
    high = sum(weights)
    while low < high:
        middle = (low + high) // 2
        if days_needed(weights, middle) <= days:
            high = middle
        else:
            low = middle + 1
    return low
    #: end
