def exactly_one(x: float, y: float) -> int:
    """Returns 1 if exactly one of both inputs is 1. Uses only neurons."""
    #: begin
    at_least_one = fires([1, 1], -0.5, [x, y])
    both = fires([1, 1], -1.5, [x, y])
    return fires([1, -1], -0.5, [at_least_one, both])
    #: end
