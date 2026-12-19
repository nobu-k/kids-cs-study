def matches(pattern: str, text: str) -> bool:
    """Returns whether the text matches a pattern with letters, dots and stars."""
    if pattern == "":
        return text == ""
    fits = text != "" and pattern[0] in [".", text[0]]
    #: begin
    if pattern[1:2] == "*":
        if matches(pattern[2:], text):
            return True
        return fits and matches(pattern, text[1:])
    return fits and matches(pattern[1:], text[1:])
    #: end
