def read_value(token: str) -> Value:
    """Returns the number or the text that a token stands for."""
    #: begin
    if token[0] == "'":
        return token[1:-1]
    return int(token)
    #: end
