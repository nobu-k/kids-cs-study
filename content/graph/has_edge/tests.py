def check(graph: Graph, source: int, target: int, expected: bool) -> None:
    what = f"g.has_edge({source}, {target})"
    check_equal(what, graph.has_edge(source, target), expected)


def test_edges_that_exist():
    g = sample()
    check(g, 0, 1, True)
    check(g, 0, 2, True)
    check(g, 4, 3, True)


def test_the_direction_matters():
    g = sample()
    check(g, 1, 4, True)
    check(g, 4, 1, False)


def test_a_way_is_not_an_edge():
    check(sample(), 0, 3, False)


def test_a_node_without_neighbors():
    check(sample(), 3, 0, False)
