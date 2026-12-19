def climb_stairs(steps: int) -> int:
    """Returns in how many ways you can climb `steps` steps, taking one or two at a time."""
    #: begin
    ways = [1, 1]
    for i in range(2, steps + 1):
        ways.append(ways[i - 1] + ways[i - 2])
    return ways[steps]
    #: end
