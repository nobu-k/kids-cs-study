def check_reversed(graph: Graph, expected: list[list[int]]) -> None:
    result = graph.reversed()
    if result is None:
        raise CheckFailed("g.reversed(): expected a graph, got None")
    check_equal("the neighbors in the new graph", sorted_neighbors(result), expected)


def test_reverse_one_edge():
    check_reversed(graph_with([[1], []]), [[], [0]])


def test_reverse_the_sample():
    check_reversed(sample(), [[], [0], [0], [1, 4], [1, 2]])


def test_nodes_without_edges_are_kept():
    check_reversed(Graph(3), [[], [], []])


def test_the_old_graph_does_not_change():
    g = sample()
    check_reversed(g, [[], [0], [0], [1, 4], [1, 2]])
    check_equal("the neighbors in the old graph", g._neighbors, sample()._neighbors)
