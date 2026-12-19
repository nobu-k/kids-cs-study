def _unlink(self, entry: Entry) -> None:
    """Takes `entry` out of the list."""
    #: begin
    entry.previous.next = entry.next
    entry.next.previous = entry.previous
    #: end
