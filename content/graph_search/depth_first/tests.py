def test_follow_a_single_way():
    g = directed(4, [(0, 1), (1, 2), (2, 3)])
    check_equal("g.depth_first(0)", g.depth_first(0), [0, 1, 2, 3])


def test_go_into_the_depth_first():
    check_equal("g.depth_first(0)", sample().depth_first(0), [0, 1, 3, 4, 2])


def test_start_somewhere_else():
    check_equal("g.depth_first(2)", sample().depth_first(2), [2, 4, 3])
    check_equal("g.depth_first(3)", sample().depth_first(3), [3])


def test_do_not_walk_in_circles():
    g = directed(3, [(0, 1), (1, 2), (2, 0)])
    check_equal("g.depth_first(0)", g.depth_first(0), [0, 1, 2])
    check_equal("g.depth_first(1)", g.depth_first(1), [1, 2, 0])


def test_edges_in_both_directions():
    g = undirected(6, [(0, 1), (0, 2), (1, 3), (4, 5)])
    check_equal("g.depth_first(3)", g.depth_first(3), [3, 1, 0, 2])
