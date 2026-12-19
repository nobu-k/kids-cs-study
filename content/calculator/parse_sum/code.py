def parse_sum(words: list[str]) -> Expression:
    """Takes a sum from the front of `words` and returns its tree."""
    #: begin
    result = parse_product(words)
    while words and words[0] in ["+", "-"]:
        operator = words.pop(0)
        result = Operation(result, operator, parse_product(words))
    return result
    #: end
