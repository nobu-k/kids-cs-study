def _link_first(self, entry: Entry) -> None:
    """Inserts `entry` at the beginning of the list."""
    #: begin
    first = self._ends.next
    entry.previous = self._ends
    entry.next = first
    first.previous = entry
    self._ends.next = entry
    #: end
