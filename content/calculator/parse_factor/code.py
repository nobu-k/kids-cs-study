def parse_factor(words: list[str]) -> Expression:
    """Takes a factor from the front of `words` and returns its tree."""
    #: begin
    if not words:
        raise ValueError("the input ends too early")
    word = words.pop(0)
    if word != "(":
        return parse_value(word)
    result = parse_sum(words)
    if not words or words.pop(0) != ")":
        raise ValueError("a ) is missing")
    return result
    #: end
