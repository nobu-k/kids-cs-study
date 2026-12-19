def unknown_words(text: str, dictionary: set[str] | dict[str, int]) -> list[str]:
    """Returns the words of `text` that are not in the set `dictionary`, each of them once."""
    #: begin
    unknown = []
    for word in words_of(text):
        if word not in dictionary and word not in unknown:
            unknown.append(word)
    return unknown
    #: end
