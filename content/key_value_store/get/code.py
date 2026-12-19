def get(tables, key):
    """Returns the value of a key. The newest table comes first."""
    #: begin
    for table in tables:
        if key in table:
            return table[key]
    return None
    #: end
