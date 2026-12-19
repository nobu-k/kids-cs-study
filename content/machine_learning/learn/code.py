def learn(
    weights: list[float], bias: float, inputs: list[float], target: int
) -> tuple[list[float], float]:
    """Returns the weights and the bias after learning from one example."""
    #: begin
    error = target - fires(weights, bias, inputs)
    weights = [weight + error * value for weight, value in zip(weights, inputs)]
    return weights, bias + error
    #: end
