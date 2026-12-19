def run_line(line: str, variables: dict[str, float]) -> float:
    """Calculates the value of `line`. If it begins with "name =", stores the value."""
    #: begin
    words = split_words(line)
    name = None
    if len(words) > 1 and words[1] == "=":
        name = words[0]
        words = words[2:]
    value = evaluate(parse_all(words), variables)
    if name is not None:
        variables[name] = value
    return value
    #: end
