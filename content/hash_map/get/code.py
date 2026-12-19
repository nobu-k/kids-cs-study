def get(self, key: str) -> int | None:
    """Returns the value that belongs to `key`, or None if there is none."""
    #: begin
    for entry in self._buckets[self._bucket_index(key)]:
        if entry.key == key:
            return entry.value
    return None
    #: end
