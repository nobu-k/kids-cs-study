def insert(self, key, value):
    """Stores `value` for `key`. Replaces the old value if there is one."""
    #: begin
    for entry in self._buckets[self._bucket_index(key)]:
        if entry.key == key:
            entry.value = value
            return
    if self._length == len(self._buckets):
        self._grow()
    self._buckets[self._bucket_index(key)].append(Entry(key, value))
    self._length += 1
    #: end
