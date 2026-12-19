def pick_forks(philosopher: int, count: int) -> tuple[int, int]:
    """Returns the forks of a philosopher, in the order in which to take them."""
    #: begin
    left = philosopher
    right = (philosopher + 1) % count
    return min(left, right), max(left, right)
    #: end
