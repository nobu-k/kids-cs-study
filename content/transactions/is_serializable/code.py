def is_serializable(pairs: list[tuple[int, int]]) -> bool:
    """Returns whether the arrows between the transactions contain no circle."""
    arrows = set(pairs)
    while arrows:
        #: bug
        return False
        #: begin
        later = {b for _, b in arrows}
        remaining = {(a, b) for a, b in arrows if a in later}
        if remaining == arrows:
            return False
        arrows = remaining
        #: end
    return True
