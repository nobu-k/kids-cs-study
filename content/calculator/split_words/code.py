def split_words(text: str) -> list[str]:
    """Returns the numbers, names and signs of `text` as a list of texts."""
    #: begin
    words = []
    start = 0
    while start < len(text):
        end = word_end(text, start)
        if text[start] != " ":
            words.append(text[start:end])
        start = end
    return words
    #: end
