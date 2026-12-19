def climb_with_recursion(steps: int) -> int:
    """Returns in how many ways you can climb `steps` steps, taking one or two at a time."""
    #: begin
    if steps < 2:
        return 1
    return climb_with_recursion(steps - 1) + climb_with_recursion(steps - 2)
    #: end
