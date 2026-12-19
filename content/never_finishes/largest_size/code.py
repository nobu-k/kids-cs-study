from collections.abc import Callable


def largest_size(steps_for: Callable[[int], int], limit: int) -> int:
    """Returns the largest n for which `steps_for(n)` is not more than `limit`."""
    #: begin
    n = 0
    while steps_for(n + 1) <= limit:
        n += 1
    return n
    #: end
