def put(self, key: str, value: int) -> None:
    """Stores `value` for `key`. If the cache is full, another entry is forgotten."""
    #: begin
    entry = self._entries.get(key)
    if entry is None:
        self._add(key, value)
        return
    entry.value = value
    self._unlink(entry)
    self._link_first(entry)
    #: end
