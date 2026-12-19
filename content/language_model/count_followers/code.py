def count_followers(words: list[str]) -> dict[str, dict[str, int]]:
    """Returns how often each word follows each other word."""
    #: begin
    counts = {}
    for word, follower in zip(words, words[1:]):
        followers = counts.setdefault(word, {})
        followers[follower] = followers.get(follower, 0) + 1
    return counts
    #: end
