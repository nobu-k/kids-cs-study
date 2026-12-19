#: baseline Node: sorted keys, and the children between them
from bisect import bisect_left, bisect_right
from collections.abc import Sequence

# A node with more keys is split into two.
MAX_KEYS = 4


class Node:
    """A node with sorted keys. A leaf has no children, others have one more than keys."""

    def __init__(self, keys: list[int], children: Sequence[Node] = ()) -> None:
        self.keys = list(keys)
        self.children = list(children)


#: sections
