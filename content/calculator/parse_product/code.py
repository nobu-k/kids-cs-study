def parse_product(words: list[str]) -> Expression:
    """Takes a product from the front of `words` and returns its tree."""
    #: begin
    result = parse_factor(words)
    while words and words[0] in ["*", "/"]:
        operator = words.pop(0)
        result = Operation(result, operator, parse_factor(words))
    return result
    #: end
