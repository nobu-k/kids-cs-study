def dedup(self) -> None:
    """Keeps only the first of neighboring equal elements."""
    #: begin
    kept = 0
    for i in range(self._length):
        if kept == 0 or self[i] != self[kept - 1]:
            self.swap(kept, i)
            kept += 1
    self.truncate(kept)
    #: end
