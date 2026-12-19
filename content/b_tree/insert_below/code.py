def insert(root: Node, key: int) -> Node:
    """Inserts a key into a tree, and returns its root."""
    parts = insert_below(root, key)
    if parts is None:
        return root
    middle, right = parts
    return Node([middle], [root, right])


def insert_below(node: Node, key: int) -> tuple[int, Node] | None:
    """Inserts a key. Returns the result of `split` if the node was divided, or None."""
    position = bisect_left(node.keys, key)
    #: begin
    if not node.children:
        node.keys.insert(position, key)
    else:
        parts = insert_below(node.children[position], key)
        if parts is not None:
            middle, right = parts
            node.keys.insert(position, middle)
            node.children.insert(position + 1, right)
    #: end
    return split(node) if len(node.keys) > MAX_KEYS else None
