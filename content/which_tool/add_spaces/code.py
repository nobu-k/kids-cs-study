def last_words(text: str, words: list[str]) -> list[str | None]:
    """Returns for each position a word that ends there, or None.

    The text in front of this word can be split, too.
    """
    result: list[str | None] = [None] * (len(text) + 1)
    result[0] = ""
    for end in range(1, len(text) + 1):
        for word in words:
            start = end - len(word)
            if start >= 0 and result[start] is not None and text[start:end] == word:
                result[end] = word
    return result


def add_spaces(text: str, words: list[str]) -> str | None:
    """Returns the text with spaces between its words, or None if that is not possible."""
    last_word = last_words(text, words)
    #: begin
    if last_word[-1] is None:
        return None
    result = []
    end = len(text)
    while end > 0:
        result.append(last_word[end])
        end -= len(last_word[end])
    result.reverse()
    return " ".join(result)
    #: end
