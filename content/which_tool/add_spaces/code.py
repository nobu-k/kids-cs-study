def add_spaces(text, words):
    """Returns the text with spaces between its words, or None if that is not possible."""
    #: begin
    # For each position, a word that ends there, if the text in front of it can be split.
    last_word = [None] * (len(text) + 1)
    last_word[0] = ""
    for end in range(1, len(text) + 1):
        for word in words:
            start = end - len(word)
            if start >= 0 and last_word[start] is not None and text[start:end] == word:
                last_word[end] = word
    if last_word[-1] is None:
        return None

    result = []
    end = len(text)
    while end > 0:
        result.append(last_word[end])
        end -= len(last_word[end])
    return " ".join(reversed(result))
    #: end
