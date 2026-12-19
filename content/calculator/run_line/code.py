def run_line(line, variables):
    """Calculates the value of `line`. If it begins with "name =", stores the value."""
    #: begin
    words = split_words(line)
    name = None
    if len(words) > 1 and words[1] == "=":
        name = words[0]
        words = words[2:]
    expression = parse_sum(words)
    if words:
        raise ValueError(f"{words[0]} is not expected here")
    value = evaluate(expression, variables)
    if name is not None:
        variables[name] = value
    return value
    #: end
