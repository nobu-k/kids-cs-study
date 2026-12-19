def most_likely(followers):
    """Returns the most frequent word."""
    #: begin
    return max(sorted(followers), key=lambda word: followers[word])
    #: end
