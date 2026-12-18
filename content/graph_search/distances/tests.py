def test_distances_along_a_single_way():
    g = directed(4, [(0, 1), (1, 2), (2, 3)])
    check_equal("g.distances(0)", g.distances(0), [0, 1, 2, 3])


def test_the_shortest_way_counts():
    check_equal("g.distances(0)", sample().distances(0), [0, 1, 1, 2, 2])
    # The way 0, 1, 2, 3 is longer than the direct edge.
    g = directed(4, [(0, 1), (1, 2), (2, 3), (0, 3)])
    check_equal("g.distances(0)", g.distances(0), [0, 1, 2, 1])


def test_nodes_that_cannot_be_reached():
    check_equal("g.distances(2)", sample().distances(2), [None, None, 0, 2, 1])


def test_distances_in_a_circle():
    g = undirected(6, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)])
    check_equal("g.distances(0)", g.distances(0), [0, 1, 2, 3, 2, 1])


def test_a_single_node():
    check_equal("g.distances(0)", Graph(1).distances(0), [0])
