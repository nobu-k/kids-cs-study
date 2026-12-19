#: baseline Node: a value, the children and the height
class Node:
    """An element of a tree."""

    def __init__(self, value: int) -> None:
        self.value = value
        # The children, or None.
        self.left: Node | None = None
        self.right: Node | None = None
        # The number of levels of the tree whose root is this node.
        self.height = 1


#: show
class BalancedTree:
    """A search tree in which the two sides of each node have nearly the same height."""

    #: baseline Field _root, constructor, _height(node)
    def __init__(self) -> None:
        """Creates an empty tree."""
        # The node at the top, or None if the tree is empty.
        self._root: Node | None = None

    def _height(self, node: Node | None) -> int:
        """Returns the height of the tree below `node`, which may be None."""
        return 0 if node is None else node.height

    #: sections
