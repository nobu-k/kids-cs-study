#: baseline Entry: a key and its value
class Entry:
    """A key and the value that belongs to it."""

    def __init__(self, key: str, value: int) -> None:
        self.key = key
        self.value = value


#: show
class HashMap:
    """Finds the value that belongs to a key. The keys are texts."""

    #: baseline Fields _buckets and _length, constructor, len(m), _bucket_index(key)
    def __init__(self) -> None:
        """Creates an empty map with 4 buckets."""
        # Each bucket is a list of entries.
        self._buckets: list[list[Entry]] = [[] for _ in range(4)]
        # The number of entries in all buckets.
        self._length = 0

    def __len__(self) -> int:
        """`len(m)`: returns the number of entries."""
        return self._length

    def _bucket_index(self, key: str) -> int:
        """Returns the index of the bucket in which `key` belongs."""
        return self._hash(key) % len(self._buckets)

    #: sections
