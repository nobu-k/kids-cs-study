def merge_counts(first, second):
    """Returns everything that both computers know about the counts."""
    #: begin
    return [max(a, b) for a, b in zip(first, second)]
    #: end
