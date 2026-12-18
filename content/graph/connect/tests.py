def test_connect_two_nodes():
    g = Graph(3)
    g.connect(0, 2)
    check_equal("the neighbors", sorted_neighbors(g), [[2], [], [0]])


def test_the_order_does_not_matter():
    g = Graph(3)
    g.connect(2, 0)
    check_equal("the neighbors", sorted_neighbors(g), [[2], [], [0]])


def test_connect_several_nodes():
    g = Graph(4)
    for a, b in [(0, 1), (0, 2), (1, 2), (2, 3)]:
        g.connect(a, b)
    check_equal("the neighbors", sorted_neighbors(g), [[1, 2], [0, 2], [0, 1, 3], [2]])
