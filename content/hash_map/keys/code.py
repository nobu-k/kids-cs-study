def keys(self) -> list[str]:
    """Returns a list of all keys, in no particular order."""
    #: begin
    result = []
    for bucket in self._buckets:
        for entry in bucket:
            result.append(entry.key)
    return result
    #: end
