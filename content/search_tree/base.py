#: provided Import: deque, a ready-made queue
from collections import deque


#: baseline Node: a value, the left and the right child
class Node:
    """An element of a tree."""

    def __init__(
        self, value: int, left: Node | None = None, right: Node | None = None
    ) -> None:
        self.value = value
        # The child on the left, or None. All elements on this side are smaller.
        self.left = left
        # The child on the right, or None. All elements on this side are greater.
        self.right = right


#: show
class SearchTree:
    """A binary search tree: an ordered collection without equal elements."""

    #: baseline Field _root, constructor
    def __init__(self) -> None:
        """Creates an empty tree."""
        # The node at the top, or None if the tree is empty.
        self._root: Node | None = None

    #: sections
