def _drop_oldest(self) -> None:
    """Removes the least recently used entry."""
    #: begin
    oldest = self._ends.previous
    self._unlink(oldest)
    del self._entries[oldest.key]
    #: end
