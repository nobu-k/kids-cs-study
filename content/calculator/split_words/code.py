def split_words(text):
    """Returns the numbers, names and signs of `text` as a list of texts."""
    #: begin
    words = []
    start = 0
    while start < len(text):
        end = start + 1
        if text[start].isdigit():
            while end < len(text) and (text[end].isdigit() or text[end] == "."):
                end += 1
        elif text[start].isalpha():
            while end < len(text) and text[end].isalpha():
                end += 1
        if text[start] != " ":
            words.append(text[start:end])
        start = end
    return words
    #: end
