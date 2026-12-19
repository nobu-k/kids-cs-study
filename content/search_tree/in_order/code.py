def in_order(self) -> list[int]:
    """Returns a list of all elements in ascending order."""
    result = []
    self._visit(self._root, result)
    return result

def _visit(self, node: Node | None, result: list[int]) -> None:
    """Appends the elements of the tree below `node` to `result`, in order."""
    #: begin
    if node is not None:
        self._visit(node.left, result)
        result.append(node.value)
        self._visit(node.right, result)
    #: end
