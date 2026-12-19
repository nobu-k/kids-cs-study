def split(node: Node) -> tuple[int, Node]:
    """Keeps the left half in the node. Returns the middle key and a node with the right half."""
    middle = len(node.keys) // 2
    #: begin
    key = node.keys[middle]
    right = Node(node.keys[middle + 1 :], node.children[middle + 1 :])
    del node.keys[middle:]
    del node.children[middle + 1 :]
    return key, right
    #: end
