def _add(self, key: str, value: int) -> None:
    """Adds an entry for a new key. If the cache is full, another entry is forgotten."""
    #: begin
    if len(self._entries) == self._capacity:
        self._drop_oldest()
    entry = Entry(key, value)
    self._entries[key] = entry
    self._link_first(entry)
    #: end
