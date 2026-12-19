def roll_back(data, changes):
    """Undoes the changes: pairs of a key and its old value."""
    #: begin
    for key, old in reversed(changes):
        if old is None:
            del data[key]
        else:
            data[key] = old
    #: end
