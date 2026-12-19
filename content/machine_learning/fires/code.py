def fires(weights: list[float], bias: float, inputs: list[float]) -> int:
    """Returns 1 if the weighted inputs and the bias add up to more than 0."""
    #: begin
    total = bias + sum(weight * value for weight, value in zip(weights, inputs))
    return int(total > 0)
    #: end
