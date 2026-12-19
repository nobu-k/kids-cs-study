def growth(steps: int, doubled: int) -> str:
    """Returns the cost of a program with these numbers of steps for n and for 2n elements."""
    #: begin
    if doubled == steps:
        return "O(1)"
    if 2 * doubled < 3 * steps:
        return "O(log n)"
    if doubled < 3 * steps:
        return "O(n)"
    return "O(n²)"
    #: end
