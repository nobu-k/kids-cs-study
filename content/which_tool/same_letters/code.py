def same_letters(words: list[str]) -> list[list[str]]:
    """Returns groups of the words that consist of the same letters."""
    #: begin
    groups = {}
    for word in words:
        key = "".join(sorted(word))
        groups.setdefault(key, []).append(word)
    return list(groups.values())
    #: end
