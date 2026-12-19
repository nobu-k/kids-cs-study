def build_index(words: list[str]) -> Index:
    """Returns a dict with the list of the words that match each pattern."""
    #: begin
    index = {}
    for word in words:
        for pattern in patterns(word):
            if pattern not in index:
                index[pattern] = []
            index[pattern].append(word)
    return index
    #: end
