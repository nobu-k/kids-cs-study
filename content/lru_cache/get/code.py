def get(self, key: str) -> int | None:
    """Returns the value for `key`, or None if it is not in the cache."""
    #: begin
    entry = self._entries.get(key)
    if entry is None:
        return None
    self._unlink(entry)
    self._link_first(entry)
    return entry.value
    #: end
