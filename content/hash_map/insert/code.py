def insert(self, key: str, value: int) -> None:
    """Stores `value` for `key`. Replaces the old value if there is one."""
    bucket = self._buckets[self._bucket_index(key)]
    #: bug
    # TODO: replace the value of the key, or add a new entry
    #: begin
    for entry in bucket:
        if entry.key == key:
            entry.value = value
            return
    bucket.append(Entry(key, value))
    self._length += 1
    #: end
    if self._length > len(self._buckets):
        # The buckets get too long. A later section is about this.
        self._grow()
