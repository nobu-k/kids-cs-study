def level_order(self) -> list[int]:
    """Returns a list of all elements, level by level, each from left to right."""
    #: begin
    result = []
    queue = deque([self._root])
    while queue:
        node = queue.popleft()
        if node is not None:
            result.append(node.value)
            queue.append(node.left)
            queue.append(node.right)
    return result
    #: end
