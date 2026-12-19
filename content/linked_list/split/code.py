def split(self) -> LinkedList:
    """Removes the second half of the elements and returns it as a list.

    If the length is odd, this list keeps one element more than the other.
    """
    #: begin
    second_half = LinkedList()
    if self._head is not None:
        slow = fast = self._head
        while fast.next is not None and fast.next.next is not None:
            slow = slow.next
            fast = fast.next.next
        second_half._head = slow.next
        slow.next = None
    return second_half
    #: end
