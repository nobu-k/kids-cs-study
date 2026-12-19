def majority(votes: list[str], computers: int) -> str | None:
    """Returns the value that more than half of all computers have voted for, or None."""
    #: begin
    for value in votes:
        if 2 * votes.count(value) > computers:
            return value
    return None
    #: end
