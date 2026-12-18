def test_follow_a_single_way():
    g = directed(4, [(0, 1), (1, 2), (2, 3)])
    check_equal("g.breadth_first(0)", g.breadth_first(0), [0, 1, 2, 3])


def test_visit_the_nearest_nodes_first():
    check_equal("g.breadth_first(0)", sample().breadth_first(0), [0, 1, 2, 3, 4])
    g = directed(6, [(0, 1), (1, 2), (2, 3), (0, 4), (4, 5)])
    check_equal("g.breadth_first(0)", g.breadth_first(0), [0, 1, 4, 2, 5, 3])


def test_visit_each_node_only_once():
    # Three ways lead from 0 to 4.
    g = directed(5, [(0, 1), (0, 2), (0, 3), (1, 4), (2, 4), (3, 4)])
    check_equal("g.breadth_first(0)", g.breadth_first(0), [0, 1, 2, 3, 4])


def test_do_not_walk_in_circles():
    g = directed(3, [(0, 1), (1, 2), (2, 0)])
    check_equal("g.breadth_first(1)", g.breadth_first(1), [1, 2, 0])


def test_nodes_that_cannot_be_reached():
    check_equal("g.breadth_first(2)", sample().breadth_first(2), [2, 4, 3])
    check_equal("g.breadth_first(3)", sample().breadth_first(3), [3])
