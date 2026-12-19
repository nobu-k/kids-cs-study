def check(graph: Graph, expected: bool) -> None:
    check_equal("g.has_cycle()", graph.has_cycle(), expected)


def test_a_cycle():
    check(directed(4, [(0, 1), (1, 2), (2, 3), (3, 0)]), True)


def test_two_ways_to_a_node_are_not_a_cycle():
    check(directed(4, [(0, 1), (0, 2), (1, 3), (2, 3)]), False)
    check(sample(), False)


def test_a_cycle_that_does_not_contain_the_first_node():
    check(directed(4, [(0, 1), (1, 2), (2, 3), (3, 1)]), True)


def test_a_cycle_that_cannot_be_reached_from_the_first_node():
    check(directed(5, [(0, 1), (2, 3), (3, 4), (4, 2)]), True)


def test_tiny_cycles():
    check(directed(2, [(0, 1), (1, 0)]), True)
    check(directed(2, [(0, 1), (1, 1)]), True)


def test_no_edges():
    check(Graph(3), False)


def test_an_edge_to_an_earlier_search():
    check(directed(3, [(0, 1), (2, 0), (2, 1)]), False)
