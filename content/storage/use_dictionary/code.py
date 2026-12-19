def use_dictionary(column: list[str]) -> tuple[list[str], list[int]]:
    """Returns the different values, and the index of each value of the column."""
    words = []
    codes = []
    #: begin
    for value in column:
        if value not in words:
            words.append(value)
        codes.append(words.index(value))
    #: end
    return words, codes
