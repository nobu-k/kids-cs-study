def _unlink(self, entry):
    """Takes `entry` out of the list."""
    #: begin
    entry.previous.next = entry.next
    entry.next.previous = entry.previous
    #: end
