def build_index(texts: list[list[str]]) -> dict[str, list[int]]:
    """Returns a map from each word to the numbers of its texts."""
    index = {}
    #: begin
    for number, text in enumerate(texts):
        for word in text:
            numbers = index.setdefault(word, [])
            if not numbers or numbers[-1] != number:
                numbers.append(number)
    #: end
    return index
