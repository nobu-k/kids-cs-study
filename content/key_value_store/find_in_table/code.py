def find_in_table(table, index, step, key):
    """Returns the value of a key, reading only one block of the table."""
    #: begin
    start = None
    for first, position in index:
        if first <= key:
            start = position
    if start is None:
        return None
    for other, value in table[start : start + step]:
        if other == key:
            return value
    return None
    #: end
