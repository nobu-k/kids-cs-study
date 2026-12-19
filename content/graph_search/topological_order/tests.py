def check_order(graph: Graph) -> None:
    order = graph.topological_order()
    if order is None:
        raise CheckFailed("g.topological_order(): expected a list of nodes, got None")
    nodes = list(range(len(graph)))
    check_equal(f"the nodes in {order} (sorted by the test)", sorted(order), nodes)
    for source in order:
        for target in graph._neighbors[source]:
            if order.index(target) <= order.index(source):
                raise CheckFailed(f"{source} has to be before {target}, but the order is {order}")


def test_get_dressed():
    check_order(directed(4, [(0, 2), (1, 2), (1, 3)]))


def test_only_one_order_is_possible():
    g = directed(4, [(2, 0), (0, 3), (3, 1)])
    check_equal("g.topological_order()", g.topological_order(), [2, 0, 3, 1])


def test_a_node_that_waits_for_several_others():
    check_order(sample())
    check_order(directed(6, [(5, 0), (4, 0), (3, 0), (0, 1), (5, 1), (1, 2)]))


def test_nothing_has_to_wait():
    check_order(Graph(3))


def test_a_cycle():
    g = directed(3, [(0, 1), (1, 2), (2, 0)])
    check_equal("g.topological_order()", g.topological_order(), None)


def test_a_cycle_behind_other_nodes():
    g = directed(5, [(0, 1), (1, 2), (2, 3), (3, 1), (0, 4)])
    check_equal("g.topological_order()", g.topological_order(), None)
