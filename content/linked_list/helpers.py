# Functions used by the tests.
def list_of(values: list[int]) -> LinkedList:
    """Creates a linked list with the given elements."""
    result = LinkedList()
    for value in reversed(values):
        result._head = Node(value, result._head)
    return result


def elements(linked_list: LinkedList) -> list[int]:
    """Returns the elements as a Python list."""
    result = []
    node = linked_list._head
    while node is not None:
        if len(result) == 10000:
            raise CheckFailed("the list never ends: a node points back to an earlier one")
        result.append(node.value)
        node = node.next
    return result
