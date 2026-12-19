def get_fresh(entries: dict[str, tuple[str, int]], key: str, now: int) -> str | None:
    """Returns the value of a key, if it has not expired yet."""
    #: begin
    if key not in entries:
        return None
    value, expires = entries[key]
    return value if now < expires else None
    #: end
