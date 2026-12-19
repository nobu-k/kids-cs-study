def __len__(self) -> int:
    """`len(l)`: returns the number of elements."""
    #: begin
    count = 0
    node = self._head
    while node is not None:
        count += 1
        node = node.next
    return count
    #: end
