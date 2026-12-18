def merge(self, other):
    """Moves the elements of `other` into this list.

    Both lists must be sorted, and the result is sorted, too. If two elements
    are equal, the one from this list goes first.
    """
    #: begin
    before_first = last = Node(None, None)
    a, b = self._head, other._head
    while a is not None and b is not None:
        if b.value < a.value:
            last.next = b
            b = b.next
        else:
            last.next = a
            a = a.next
        last = last.next
    last.next = a if a is not None else b
    self._head = before_first.next
    other._head = None
    #: end
