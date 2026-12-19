def days_needed(weights: list[int], capacity: int) -> int:
    """Returns how many days a truck needs that can carry `capacity` per day."""
    #: begin
    days = 0
    loaded = capacity
    for weight in weights:
        if loaded + weight > capacity:
            days += 1
            loaded = 0
        loaded += weight
    return days
    #: end
