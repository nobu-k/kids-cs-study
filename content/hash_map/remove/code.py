def remove(self, key: str) -> int | None:
    """Removes the entry of `key` and returns its value.

    Returns None if there is no such entry.
    """
    #: begin
    bucket = self._buckets[self._bucket_index(key)]
    for i, entry in enumerate(bucket):
        if entry.key == key:
            del bucket[i]
            self._length -= 1
            return entry.value
    return None
    #: end
