#: baseline Node: a value and the next node
class Node:
    """An element of a list."""

    def __init__(self, value: int, next: Node | None) -> None:
        self.value = value
        # The next node, or None at the end of the list.
        self.next = next


#: show
class LinkedList:
    """A chain of nodes. Each node knows the next one."""

    #: baseline Field _head, constructor
    def __init__(self) -> None:
        """Creates an empty list."""
        # The first node, or None if the list is empty.
        self._head: Node | None = None

    #: sections
