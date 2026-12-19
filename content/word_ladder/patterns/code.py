def patterns(word: str) -> list[str]:
    """Returns `word` with a gap instead of the first letter, the second letter, ..."""
    #: begin
    result = []
    for i in range(len(word)):
        result.append(word[:i] + "_" + word[i + 1 :])
    return result
    #: end
