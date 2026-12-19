def get_fresh(entries, key, now):
    """Returns the value of a key, if it has not expired yet."""
    #: begin
    if key not in entries:
        return None
    value, expires = entries[key]
    return value if now < expires else None
    #: end
