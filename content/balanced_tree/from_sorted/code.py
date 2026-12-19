@classmethod
def from_sorted(cls, values: list[int]) -> BalancedTree:
    """Creates a tree from different elements in ascending order."""
    tree = cls()
    tree._root = tree._build(values, 0, len(values))
    return tree

def _build(self, values: list[int], low: int, high: int) -> Node | None:
    """Creates a tree from the elements from `low` up to, but not including, `high`.

    Returns its root, or None if there are no elements.
    """
    #: begin
    if low == high:
        return None
    middle = (low + high) // 2
    node = Node(values[middle])
    node.left = self._build(values, low, middle)
    node.right = self._build(values, middle + 1, high)
    self._update_height(node)
    return node
    #: end
