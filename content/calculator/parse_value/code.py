def parse_value(word: str) -> Expression:
    """Returns the Number or the Name for a single word."""
    #: begin
    if word[0].isdigit():
        return Number(float(word))
    if word[0].isalpha():
        return Name(word)
    raise ValueError(f"{word} is not expected here")
    #: end
