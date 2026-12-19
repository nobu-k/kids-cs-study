def two_groups(self) -> list[int] | None:
    """Divides the nodes into two groups, so that no neighbors are in the same one.

    Returns a list with the group of each node, 0 or 1, or None if it is
    impossible. Every edge must lead in both directions.
    """
    #: begin
    groups: list[int | None] = [None] * len(self)
    for start in range(len(self)):
        if groups[start] is None and not self._fill_groups(start, groups):
            return None
    return groups
    #: end
