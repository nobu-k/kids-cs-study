def tokens(query: str) -> list[str]:
    """Returns the words, signs and texts of a query."""
    pieces = []
    rest = query.strip()
    while rest:
        #: bug
        length = len(rest)
        #: begin
        length = 1
        if rest[0] == "'":
            length = rest.index("'", 1) + 1
        elif is_word(rest[0]):
            while length < len(rest) and is_word(rest[length]):
                length += 1
        #: end
        pieces.append(rest[:length])
        rest = rest[length:].strip()
    return pieces
