def parse_all(words: list[str]) -> Expression:
    """Returns the tree of all words. No word may be left over."""
    #: begin
    result = parse_sum(words)
    if words:
        raise ValueError(f"{words[0]} is not expected here")
    return result
    #: end
