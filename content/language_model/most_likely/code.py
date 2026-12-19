def most_likely(followers: dict[str, int]) -> str:
    """Returns the most frequent word."""
    #: begin
    return max(sorted(followers), key=lambda word: followers[word])
    #: end
