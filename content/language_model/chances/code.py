def chances(scores: list[float], temperature: float) -> list[float]:
    """Returns the chance for each score. All of them add up to 1."""
    #: begin
    powers = [math.exp(score / temperature) for score in scores]
    total = sum(powers)
    return [power / total for power in powers]
    #: end
