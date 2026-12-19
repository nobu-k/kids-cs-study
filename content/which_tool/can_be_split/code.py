def can_be_split(text: str, words: list[str]) -> bool:
    """Returns whether the text consists of words of the list."""
    #: begin
    # For each position, whether the text in front of it can be split.
    possible = [False] * (len(text) + 1)
    possible[0] = True
    for end in range(1, len(text) + 1):
        for word in words:
            start = end - len(word)
            if start >= 0 and possible[start] and text[start:end] == word:
                possible[end] = True
    return possible[-1]
    #: end
