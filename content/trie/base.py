#: baseline Node: the children by letter, and whether a word ends here
class Node:
    """The place in the tree that you reach with certain letters."""

    def __init__(self) -> None:
        # The next node for each letter that can follow.
        self.children: dict[str, Node] = {}
        # Whether the letters on the way to this node are a complete word.
        self.is_word = False


#: show
class Trie:
    """A set of words. Words that begin alike share the nodes of their beginning."""

    #: baseline Field _root, constructor
    def __init__(self) -> None:
        """Creates an empty trie."""
        # The node for no letters at all. It always exists.
        self._root = Node()

    #: sections
