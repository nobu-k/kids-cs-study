def test_three_components():
    g = undirected(7, [(0, 1), (0, 2), (1, 2), (3, 4), (4, 5)])
    check_equal("g.components()", g.components(), [0, 0, 0, 1, 1, 1, 2])


def test_everything_is_connected():
    g = undirected(4, [(0, 3), (3, 1), (1, 2)])
    check_equal("g.components()", g.components(), [0, 0, 0, 0])


def test_nothing_is_connected():
    check_equal("g.components()", Graph(3).components(), [0, 1, 2])


def test_components_whose_numbers_are_mixed():
    g = undirected(6, [(0, 4), (1, 3), (3, 5)])
    check_equal("g.components()", g.components(), [0, 1, 2, 1, 0, 1])


def test_an_empty_graph():
    check_equal("g.components()", Graph(0).components(), [])
