#: include ../shared/min_heap.py


#: provided Leaf (letter) and Branch (left, right): the nodes of the code tree
# A tree begins with one of these nodes.
type Tree = Leaf | Branch


class Leaf:
    """The end of a way through the tree: a letter."""

    def __init__(self, letter: str) -> None:
        self.letter = letter


class Branch:
    """A place where the way goes on to the left (0) or to the right (1)."""

    def __init__(self, left: Tree, right: Tree) -> None:
        self.left = left
        self.right = right


#: sections
