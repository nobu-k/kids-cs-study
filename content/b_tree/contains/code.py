def contains(node: Node, key: int) -> bool:
    """Returns whether the key is in the tree below this node."""
    #: begin
    position = bisect_left(node.keys, key)
    if position < len(node.keys) and node.keys[position] == key:
        return True
    if not node.children:
        return False
    return contains(node.children[position], key)
    #: end
