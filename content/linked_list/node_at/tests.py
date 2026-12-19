def test_each_position():
    l = list_of([7, 2, 9])
    for position, value in enumerate([7, 2, 9]):
        node = l._node_at(position)
        if not isinstance(node, Node):
            raise CheckFailed(f"l._node_at({position}): expected a node, got {node!r}")
        check_equal(f"the value of l._node_at({position})", node.value, value)


def test_it_is_the_node_of_the_list():
    l = list_of([7, 2, 9])
    check_equal("l._node_at(1) is the second node", l._node_at(1) is l._head.next, True)


def test_the_list_is_too_short():
    l = list_of([7, 2, 9])
    check_equal("l._node_at(3)", l._node_at(3), None)
    check_equal("l._node_at(9)", l._node_at(9), None)


def test_an_empty_list():
    check_equal("l._node_at(0)", LinkedList()._node_at(0), None)
