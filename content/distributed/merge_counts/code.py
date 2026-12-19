def merge_counts(first: list[int], second: list[int]) -> list[int]:
    """Returns everything that both computers know about the counts."""
    #: begin
    return [max(a, b) for a, b in zip(first, second)]
    #: end
