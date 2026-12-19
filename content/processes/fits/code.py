def fits(pattern: str, name: str) -> bool:
    """Returns whether the name fits the pattern, with at most one star."""
    #: begin
    if "*" not in pattern:
        return name == pattern
    start, end = pattern.split("*")
    long_enough = len(name) >= len(start) + len(end)
    return long_enough and name.startswith(start) and name.endswith(end)
    #: end
