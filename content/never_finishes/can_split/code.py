def can_split(values: list[int]) -> bool:
    """Returns whether the values can be split into two groups with the same sum."""
    if sum(values) % 2 == 1:
        return False
    half = sum(values) // 2
    #: bug
    return can_reach(values, half)


def can_reach(values: list[int], amount: int) -> bool:
    """Returns whether some of the values have this sum."""
    if amount == 0:
        return True
    if not values or amount < 0:
        return False
    others = values[1:]
    return can_reach(others, amount) or can_reach(others, amount - values[0])
    #: begin
    reachable = {0}
    for value in values:
        reachable |= {amount + value for amount in reachable}
    return half in reachable
    #: end
