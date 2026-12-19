KEYWORDS = ["SELECT", "FROM", "JOIN", "WHERE", "GROUP", "ORDER", "LIMIT"]


def split_clauses(tokens: list[str]) -> dict[str, list[str]]:
    """Returns a map from each keyword to the tokens after it."""
    clauses = {}
    current = None
    #: begin
    for token in tokens:
        if token in KEYWORDS:
            current = []
            clauses[token] = current
        elif token not in (",", "BY"):
            current.append(token)
    #: end
    return clauses
