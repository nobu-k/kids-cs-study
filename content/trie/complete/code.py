def complete(self, beginning: str) -> list[str]:
    """Returns all words that start with `beginning`, in alphabetical order."""
    #: begin
    result = []
    node = self._find_node(beginning)
    if node is not None:
        self._collect(node, beginning, result)
    return result
    #: end
