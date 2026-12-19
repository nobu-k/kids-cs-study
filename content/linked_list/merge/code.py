def merge(self, other: LinkedList) -> None:
    """Moves the elements of `other` into this list.

    Both lists must be sorted, and the result is sorted, too. If two elements
    are equal, the one from this list goes first.
    """
    # An extra node, so that there is always a last one to attach the next one to.
    before_first = last = Node(0, None)
    a, b = self._head, other._head
    #: begin
    while a is not None and b is not None:
        if b.value < a.value:
            last.next = b
            b = b.next
        else:
            last.next = a
            a = a.next
        last = last.next
    last.next = a if a is not None else b
    #: end
    self._head = before_first.next
    other._head = None
