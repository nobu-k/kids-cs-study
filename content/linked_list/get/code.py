def get(self, position: int) -> int:
    """Returns the element at `position`. The first element has the position 0.

    Raises IndexError if there is no such element.
    """
    #: begin
    current = 0
    node = self._head
    while node is not None:
        if current == position:
            return node.value
        current += 1
        node = node.next
    raise IndexError(f"there is no element {position}")
    #: end
