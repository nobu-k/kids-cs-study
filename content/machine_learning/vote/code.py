def vote(examples: list[Example], x: float, y: float, k: int) -> str:
    """Returns the most frequent label among the k nearest examples."""
    #: begin
    ordered = sorted(examples, key=lambda other: (other.x - x) ** 2 + (other.y - y) ** 2)
    labels = [example.label for example in ordered[:k]]
    return max(set(labels), key=labels.count)
    #: end
