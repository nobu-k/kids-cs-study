def matches_simple(pattern: str, text: str) -> bool:
    """Returns whether the text matches a pattern of letters and dots."""
    #: begin
    if pattern == "" or text == "":
        return pattern == text
    if pattern[0] != "." and pattern[0] != text[0]:
        return False
    return matches_simple(pattern[1:], text[1:])
    #: end
