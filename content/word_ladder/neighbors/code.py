def neighbors(index: Index, word: str) -> list[str]:
    """Returns the words that differ from `word` in exactly one letter."""
    #: begin
    result = []
    for pattern in patterns(word):
        for other in index.get(pattern, []):
            if other != word:
                result.append(other)
    return result
    #: end
