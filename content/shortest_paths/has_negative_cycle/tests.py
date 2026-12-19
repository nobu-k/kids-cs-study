def check(graph: Graph, start: int, expected: bool) -> None:
    what = f"g.has_negative_cycle({start})"
    check_equal(what, graph.has_negative_cycle(start), expected)


def test_a_negative_cycle():
    g = graph_of(4, [(0, 1, 5), (1, 2, 1), (2, 3, -3), (3, 1, 1)])
    check(g, 0, True)
    check(g, 2, True)


def test_no_cycle():
    check(sample(), 0, False)
    check(graph_of(3, [(0, 1, -2), (1, 2, -3)]), 0, False)


def test_a_cycle_with_a_positive_length():
    check(graph_of(3, [(0, 1, 2), (1, 2, -3), (2, 0, 2)]), 0, False)


def test_a_cycle_with_the_length_0():
    check(graph_of(3, [(0, 1, 2), (1, 2, -3), (2, 0, 1)]), 0, False)


def test_a_negative_cycle_that_cannot_be_reached():
    g = graph_of(4, [(0, 1, 1), (2, 3, -2), (3, 2, 1), (2, 0, 1)])
    check(g, 0, False)
    check(g, 2, True)


def test_an_edge_from_a_node_to_itself():
    check(graph_of(2, [(0, 1, 1), (1, 1, -1)]), 0, True)
