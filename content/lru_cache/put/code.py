def put(self, key, value):
    """Stores `value` for `key`. If the cache is full, another entry is forgotten."""
    #: begin
    entry = self._entries.get(key)
    if entry is not None:
        entry.value = value
        self._unlink(entry)
    else:
        if len(self._entries) == self._capacity:
            self._drop_oldest()
        entry = Entry(key, value)
        self._entries[key] = entry
    self._link_first(entry)
    #: end
