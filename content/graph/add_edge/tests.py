def test_add_one_edge():
    g = Graph(3)
    g.add_edge(0, 2)
    check_equal("the neighbors", g._neighbors, [[2], [], []])


def test_add_several_edges_to_a_node():
    g = Graph(4)
    g.add_edge(1, 3)
    g.add_edge(1, 0)
    g.add_edge(1, 2)
    check_equal("the neighbors", g._neighbors, [[], [3, 0, 2], [], []])


def test_add_edges_in_both_directions():
    g = Graph(2)
    g.add_edge(0, 1)
    g.add_edge(1, 0)
    check_equal("the neighbors", g._neighbors, [[1], [0]])


def test_build_the_graph_of_the_description():
    g = Graph(5)
    for source, target in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)]:
        g.add_edge(source, target)
    check_equal("the neighbors", g._neighbors, [[1, 2], [3, 4], [4], [], [3]])
