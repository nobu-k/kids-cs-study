def quote(text: str) -> str:
    """Returns the text with quotation marks, safe to use in SQL."""
    #: begin
    return "'" + text.replace("'", "''") + "'"
    #: end
