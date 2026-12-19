def _grow(self) -> None:
    """Doubles the number of buckets."""
    #: begin
    old_buckets = self._buckets
    self._buckets = [[] for _ in range(2 * len(old_buckets))]
    for bucket in old_buckets:
        for entry in bucket:
            self._buckets[self._bucket_index(entry.key)].append(entry)
    #: end
