def is_serializable(pairs):
    """Returns whether the arrows between the transactions contain no circle."""
    pairs = set(pairs)
    while pairs:
        #: bug
        return False
        #: begin
        later = {b for _, b in pairs}
        remaining = {(a, b) for a, b in pairs if a in later}
        if remaining == pairs:
            return False
        pairs = remaining
        #: end
    return True
