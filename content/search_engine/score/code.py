def score(word_counts: list[tuple[int, int]], texts: int) -> float:
    """Returns how well a text fits. Each pair is (times, found_in) of a word."""
    #: begin
    total = 0
    for times, found_in in word_counts:
        total += times * math.log2(texts / found_in)
    return total
    #: end
